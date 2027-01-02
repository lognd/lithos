# cuprite cards and conformance cases (v22)

Status: current

Replaces the v21 card list. Two parts: (1) rationale cards for the bug classes behind cuprite rules, in the B-card form (title; evidence with `owner/repo@commit (date: subject)` or a datasheet locator; naive design; the lithos form that is refused with `<code> <slug>`; the correct form; why); (2) one conformance case per cuprite diagnostic code, one per product for a code a role emits (CANON K3). Licence: card text CC BY 4.0, case files MIT.

Case format (fixed fields): each case is the directory `conformance/<product>/<code>_<slug>/` with `refuse/` (a minimal workspace `lithos check` must refuse with exactly the expected diagnostic), `accept/` (the same workspace with the one fix; zero diagnostics of that code; other codes only if listed in `allow`), `expect.toml` and `card.md`. The stanza below each heading is `expect.toml` verbatim; the fenced sources are the case files verbatim (`refuse/<path>` and `accept/<path>`). A `.qz` source is compiled after the quartzite case prelude generated for it (quartzite cards, Prelude), with the prelude's `use` line naming the case board (`cuprite:t@a`) in place of `esc_a`; a fence that writes its own `use cuprite:t@a.board_netlist as board;` line replaces that prelude line. A block titled `refuse/carries/carries.toml` or `accept/carries/carries.toml` is the fixture carry file of that workspace, one inline table per carry naming its fields (the `carries.toml` form of lithos 11.11, a `temp_assumed_*` table loaded as the fluorite cards preamble says; a `proofs` key holds no carry, lithos 11.11; a `facet_<name>` key gives sections of the fixture part facet `<name>`, each in place of the package's section of that name (the package's other sections kept), holding only the rows its case reads, its `dissipation` one row of a band per power mode whose box covers every operating point); part facets named in a source (`drv8323rs`, `fet_40v_2m5`, `stm32g4`) come from the fixture packages of [7.3b, What ships](../7_3b_facet_files.md#what-ships) (`lib.ti.drv8323rs`, `lib.example.fet_40v_2m5`, the `lib.st` STM32G4 identity the cases name), and `generic.*` parts are the std generics (decision Q250: `generic.gpio_out` is one push-pull output pin `o`); every other facet a case names (`fx_*`, `cap_470u_35v`, `vin_hdr`, `vin_hdr_kb`) is a fixture facet of the block at the head of this part (package `lib.fx`, `conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp`), and carries only the pins and rows its cases read. A case workspace has the case manifest of lithos 11.11 (one path `[dependencies]` entry per fixture package: `lib.fx`, `lib.st`, `lib.ti`, `lib.example`, `lib.generic`), and the conformance tool heads each `.cup` source with one `use` line per bare facet name the source writes and does not bind itself (`use lib.fx.fx_out;`, `use lib.st.stm32g474ceu6 as stm32g4;`, `use lib.ti.drv8323rs;`, `use lib.example.fet_40v_2m5;`), since a `use` binds in its own file only (lithos 3.6); `at` lines count from the first line of the printed fence, the generated head not counted. `at` is `file:line:col` of the primary span, relative to `refuse/`. Every case board that declares a bridge authors CU-B2 row 1 (`C53813 bridge_off_time_missing` otherwise; a row 1 `proved_by galena:<unit>` makes the case's PWM RTL, that unit the commit owner, CANON K6a, K37), and a case whose rule reads no bridge uses a board with none; a case of a v0.5 code, and the tier-gate case, carries a `lithos.toml` block pinning the cuprite tier (`[cuprite] version`, lithos 1.4); a case whose verb is not `check` names it in `verb` (lithos 11.11); absence codes of rows whose prover is not part of a case's workspace are listed in `allow`. A machine reader takes every ```toml block whose first line is `# case:` as one case and the following fenced blocks titled `refuse/..` or `accept/..` as its files.

## 1. Rationale cards

**CU-C1 -- the sample that landed on the ringing.** *([A] mjbots/moteus@7174925 (2026-05-07: sim: model DRV CSA settling-time and baseline phase-current noise).)*

Naive: ADC trigger at the PWM valley with a 95% duty clamp chosen by feel; at high duty the low-side window is shorter than the CSA settle and the current reading carries the switching step.
Cuprite, refused: a quartzite clamp above `board.i_a.duty_max_allowed` (0.906 at G=20 with the valley trigger's hold instant 0.5 us, before `identify(csa_step)`) -- `C53701 current_sampled_early`.
Cuprite, correct: clamp at or below `duty_max_allowed`, or raise the window (lower gain, center alignment, shorter `t_sample`).
Why: the window inequality is computed from the CSA facet, the dead time and the sample time; no one types the duty limit.
Case: `conformance/quartzite/C53701_current_sampled_early/`.

**CU-C2 -- the bus filter that let regen through.** *([A] mjbots/moteus@49eccf6 (2026-04-04: add dynamic bus voltage model for regen over-voltage simulation).)*

Naive: a 1 ms low-pass on the bus-voltage reading before the over-voltage check; during hard braking the bus rises past the capacitor rating inside the filter delay.
Cuprite, refused: a detector whose claimed `within` differs from the board row, or whose response time exceeds the row's `within` (125 us on `esc_a`) -- `C53702 regen_latency`.
Cuprite, correct: detect within the row's `d_det` (sense latency + firmware detect + chopper edge within `d_det`, 125 us on `esc_a`).
Why: the bound lives once, on the board, and the firmware proves against it.
Case: `conformance/quartzite/C53702_regen_latency/`.

**CU-C3 -- the brake chopper nobody checked.** *([A] odriverobotics/ODrive@1734f86 (2018-04-23: catch brake resistor deadtime violations); [A] odriverobotics/ODrive@f3a484d (2018-04-24: fix deadtime violation check polarity).)*

Naive: dead time checked on the three motor phases only; the brake-resistor half-bridge on its own timer channel runs with a shorter dead time and shoots through.
Cuprite, refused: a `chopper(.., driver:)` part is a bridge with its own K6b row; a short channel dead time -- `C53703 dead_time_short` on `cuprite:esc_a.brake_a.dead_time`.
Cuprite, correct: the chopper channel's `dead_time:` interval covering its row's corner sum.
Why: every declared bridge gets its row by derivation, so the forgotten half-bridge cannot be forgotten.
Case: `conformance/quartzite/C53703_dead_time_short/`.

**CU-C4 -- the gate-drive table of the wrong variant.** *([A] mjbots/moteus@73a4739 (2026-05-27: fix multiple gate drive strength mapping issues and re-tune the n1).)*

Naive: one IDRIVE table for a driver family; the board carries a sibling variant whose codes map to different currents, and the FETs switch at the wrong edge rate.
Cuprite, refused: `part drv: drv8323` -- `C53704 part_name_ambiguous`.
Cuprite, correct: `part drv: drv8323rs` (the identity pins the variant and its tables).
Why: tables are keyed by identity, so a family name cannot pick a table.
Case: `conformance/cuprite/C53704_part_name_ambiguous/`.

**CU-C5 -- the retrying short that became an interrupt storm.** *([B] TI DRV8323 datasheet SLVSDJ3D table 8-7 p48 (retry modes; no mined commit).)*

Naive: OCP set to automatic retry with nFAULT on an edge interrupt; a stuck short re-trips every retry period and the interrupt starves the control loop.
Cuprite, refused: retry mode with no storm class on the nFAULT input -- `C53716 nfault_storm_unhandled`.
Cuprite, correct: a storm class on the input (mask and escalate), or latched mode with a declared recovery.
Why: the interrupt rate follows from a datasheet row and a register value, both known before the board powers up.
Case: `conformance/cuprite/C53716_nfault_storm_unhandled/`.

**CU-C6 -- the configuration write that went nowhere.** *([B] TI DRV8323 datasheet SLVSDJ3D p14, p19 (t_wake, t_ready; no mined commit).)*

Naive: ENABLE and the SPI configuration in the first lines of `main`; the driver is still waking, the write is lost, and the part runs at its reset gain.
Cuprite, refused (ENABLE and the SPI master in quartzite, 7.3): an ENABLE write before the UVLO premise, or configuration without read-back -- `C53720 driver_bringup_sequence`.
Cuprite, correct: supply shown, wait `t_wake.hi`, write and read back, calibrate, then `drive`.
Why: the sequence is derived from facet rows, and the read-back closes the lost-write hazard.
Case: `conformance/quartzite/C53720_driver_bringup_sequence/`.

**CU-C7 -- the TVS that was sized for ESD.** *([B] TI SNOAA13 (a 0.5 Ohm source may drive about 1000 A; no mined commit).)*

Naive: a 400 W TVS on a 24 V input because it clamps at the right voltage; a load dump pushes hundreds of amps through it.
Cuprite, refused: `part tvs: fx_tvs_small` (a 5 A clamp) against `load_dump_5b` -- `C53803 clamp_sizing`.
Cuprite, correct: a part whose peak-pulse rating covers `(U_s - V_clamp)/R_i` at the event duration.
Why: the event record carries its source impedance and duration, so the current is computed, not guessed.
Case: `conformance/cuprite/C53803_clamp_sizing/`.

**CU-C8 -- the reversed battery lead.** *([B] TI SNOAA13 (reverse battery; no mined commit).)*

Naive: no reverse protection because the connector is keyed; a bench supply wired backwards destroys the bus capacitors through the FET body diodes.
Cuprite, refused: a `reverse` event with no blocking element -- `C53804 reverse_polarity`.
Cuprite, correct: a reverse-blocking FET or diode in the input path.
Why: the event is part of the case space, so the negative bus is a case, not an assumption.
Case: `conformance/cuprite/C53804_reverse_polarity/`.

**CU-C9 -- the bridge left on through a hard fault.** *([A] mjbots/moteus@b733ace (2026-05-05: get the driver disabled under hard-fault on all boards, not just moteus-r4); [A] odriverobotics/ODrive@64505c0 (2018-04-24: delay before entering DFU mode, may short the brake resistor FETs otherwise).)*

Naive: the hard-fault handler disables the driver on one board revision only; on the others the last duty stays latched in the timer.
Cuprite, refused: a panic path slower than the board's `off(br) within` bound -- `C53807 panic_path_slow`.
Cuprite, correct: a trip latency inside the bound (fabric watchdog or the generated quartzite panic prologue).
Why: the bound is a board fact every bridge inherits; no revision can opt out.
Case: `conformance/galena/C53807_panic_path_slow/`.

## 2. Conformance cases

### Fixture event table

`tables.fx_events` is a fixture package (`conformance/cuprite/_fixtures/pkgs/tables/`) in the `std.tables` pack schema of [7.4](../7_4_case_space.md), two rows in the `surge` record grammar of 7.2: `load_dump_58v = { level: 58Vdc, duration: 400ms, z_src: 1ohm, source "case fixture" }` and `load_dump_58v_unsourced`, the same record without `source` (the refusing row of `C53806 supply_event_unsourced`).

### Fixture facets

The fixture facets the cases below name, one `facet` item per identity in the `.cupp` form of [7.3b](../7_3b_facet_files.md) (file `conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp`); a value carries its unit, and every fixture facet ends with the facet-level `source datasheet(page: 1, table: "fixture")` ([7.3b, Form](../7_3b_facet_files.md#form)), so every number in it is covered and none is `R25903 row_without_source`. The header field `document.sha256` is written `generated` here: the fixture build computes the sha256 of `docs/fx.pdf` when it materialises the package and writes the hex digest in its place, so the shipped `facets.cupp` carries the real hash and this listing never goes stale (7.3b, Header). Connector fixtures state `family`, `genders`, `keying`, `positions` and `mate_table` (7.2); cable fixtures state their conductors (7.2); protective-device fixtures state `icu` and trip bands (7.9).

```cuprite
// fixture: conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp (`.cupp` form, 7.3b)
// signal parts (levels absolute; a fixture carries only the pins its cases use)
facet fx_out {
    mpn: "FX-OUT", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, reset: low } },
} source datasheet(page: 1, table: "fixture")
facet fx_out18 {
    mpn: "FX-OUT18", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: push_pull, voh_min: 1.35V, vol_max: 0.45V, reset: low } },
} source datasheet(page: 1, table: "fixture")
facet fx_od {
    mpn: "FX-OD", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: open_drain, vol_max: 0.4V, reset: high_z } },
} source datasheet(page: 1, table: "fixture")
facet fx_od_sink {
    mpn: "FX-ODS", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: open_drain, vol_max: 0.4V, iol: 3mA, reset: high_z } },
} source datasheet(page: 1, table: "fixture")
facet fx_in {
    mpn: "FX-IN", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { i: { pads: [1], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, abs_max: -0.3V..=3.6V } },
} source datasheet(page: 1, table: "fixture")
facet fx_in18 {
    mpn: "FX-IN18", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { i: { pads: [1], kind: signal, input: true, vih_min: 1.17V, vil_max: 0.63V, abs_max: -0.3V..=2.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_dnc {
    mpn: "FX-DNC", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, reset: low }, dnc1: { pads: [2], kind: dnc } },
} source datasheet(page: 1, table: "fixture")
facet fx_rst_in {
    mpn: "FX-RST_IN", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { nreset: { pads: [1], kind: signal, input: true, role: reset, vih_min: 2.0V, vil_max: 0.8V } },
} source datasheet(page: 1, table: "fixture")
facet fx_vsrc {
    mpn: "FX-VSRC", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: analog, drive: source, v: 0V..=3.0V, z: 1kohm } },
} source datasheet(page: 1, table: "fixture")
facet fx_out_g {
    mpn: "FX-OUT_G", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { o: { pads: [1], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, reset: low }, vdd: { pads: [2], kind: power_in }, gnd: { pads: [3], kind: ground } },
    rail_groups: { vdd: [vdd] },
    pin_rail: { o: vdd },
} source datasheet(page: 1, table: "fixture")
facet fx_in_g {
    mpn: "FX-IN_G", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { i: { pads: [1], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V }, vdd: { pads: [2], kind: power_in }, gnd: { pads: [3], kind: ground } },
    rail_groups: { vdd: [vdd] },
    pin_rail: { i: vdd },
} source datasheet(page: 1, table: "fixture")
facet fx_led {
    mpn: "FX-LED", maker: "fixture", class: led, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    ratings: { i_f: 0mA..=20mA },
} source datasheet(page: 1, table: "fixture")
facet fx_rx {
    mpn: "FX-RX", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { i: { pads: [1], kind: analog, input: true }, gnd: { pads: [2], kind: ground } },
} source datasheet(page: 1, table: "fixture")
// loads and regulators
facet fx_load {
    mpn: "FX-LOAD", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground } },
    power_states: { run: { vdd: 60mA..=80mA } },
    ratings: { vdd: { operating: 3.0V..=3.6V, abs_max: -0.3V..=3.6V } },
} source datasheet(page: 1, table: "fixture")
facet fx_load5 {
    mpn: "FX-LOAD5", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground } },
    power_states: { run: { vdd: 60mA..=80mA } },
    ratings: { vdd: { operating: 4.5V..=5.5V, abs_max: -0.3V..=6.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg50 {
    mpn: "FX-REG50", maker: "fixture", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=50mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg150 {
    mpn: "FX-REG150", maker: "fixture", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=150mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg_drc {
    mpn: "FX-REG_DRC", maker: "fixture", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=300mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg_drc2 {
    mpn: "FX-REG_DRC2", maker: "fixture", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.5V..=5.5V }, out: { i_max: 0mA..=300mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg_dsk {
    mpn: "FX-REG_DSK", maker: "fixture", class: regulator, package: "DSK", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground }, pg: { pads: [4], kind: signal, drive: open_drain } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=300mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg_a {
    mpn: "FX-REG_A", maker: "maker_a", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=300mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_reg_b {
    mpn: "FX-REG_B", maker: "maker_b", class: regulator, package: "DRC", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V }, out: { i_max: 0mA..=300mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_buck {
    mpn: "FX-BUCK", maker: "fixture", class: regulator, package: "QFN", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 4.5V..=5.5V }, out: { i_max: 0mA..=500mA } },
    dissipation: { run: 0W..=1.5W },
    thermal: { t_j_max: 125degC, theta_jp: 0.05[W/K] },
} source datasheet(page: 1, table: "fixture")
facet fx_ldo_nojp {
    mpn: "FX-LDO_NOJP", maker: "fixture", class: regulator, package: "SOT23", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 4.5V..=5.5V }, out: { i_max: 0mA..=150mA } },
    thermal: { t_j_max: 125degC },
} source datasheet(page: 1, table: "fixture")
facet fx_ldo_jp {
    mpn: "FX-LDO_JP", maker: "fixture", class: regulator, package: "SOT23", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 3.3V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 4.5V..=5.5V }, out: { i_max: 0mA..=150mA } },
    thermal: { t_j_max: 125degC, theta_jp: 0.02[W/K] },
} source datasheet(page: 1, table: "fixture")
facet cap_470u_35v {
    mpn: "FX-CAP_470U_35V", maker: "fixture", class: capacitor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    c: 470uF +/- 20%,
    ratings: { v: { abs_max: 0V..=35V } },
} source datasheet(page: 1, table: "fixture")
facet cap_470u_63v {
    mpn: "FX-CAP_470U_63V", maker: "fixture", class: capacitor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    c: 470uF +/- 20%,
    ratings: { v: { abs_max: 0V..=63V } },
} source datasheet(page: 1, table: "fixture")
facet fx_cap_330u_35v {
    mpn: "FX-CAP_330U_35V", maker: "fixture", class: capacitor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    c: 330uF +/- 20%,
    ratings: { v: { abs_max: 0V..=35V } },
} source datasheet(page: 1, table: "fixture")
facet fx_tvs_small {
    mpn: "FX-TVS-SMALL", maker: "fixture", class: tvs, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    models: { forward: pwl(k -> a, [ { i: 1mA, v: 36V..=40V }, { i: 2000A, v: 53V..=60V } ]) },
    ratings: { v_r: { abs_max: 0V..=33V }, i_pp: { abs_max: 0A..=5A, t_pulse: 400ms } },
} source datasheet(page: 1, table: "fixture")
facet fx_tvs_ld {
    mpn: "FX-TVS-LD", maker: "fixture", class: tvs, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    models: { forward: pwl(k -> a, [ { i: 1mA, v: 36V..=40V }, { i: 2000A, v: 53V..=60V } ]) },
    ratings: { v_r: { abs_max: 0V..=33V }, i_pp: { abs_max: 0A..=1000A, t_pulse: 400ms } },
} source datasheet(page: 1, table: "fixture")
// buses
facet fx_i2c_c {
    mpn: "FX-I2C_C", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sda: { pads: [1], kind: signal, drive: open_drain, c_pin: 0pF..=10pF, t_f: 12ns..=250ns }, scl: { pads: [2], kind: signal, drive: open_drain, c_pin: 0pF..=10pF, t_f: 12ns..=250ns } },
    af: { sda: ["i2c1.sda"], scl: ["i2c1.scl"] },
    i2c: { i2c1: { mode: fast, rise_time_max: 300ns } },
} source datasheet(page: 1, table: "fixture")
facet fx_i2c_t {
    mpn: "FX-I2C_T", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sda: { pads: [1], kind: signal, drive: open_drain, c_pin: 0pF..=10pF, t_f: 12ns..=250ns }, scl: { pads: [2], kind: signal, input: true, c_pin: 0pF..=10pF } },
    i2c_target: { addr: 0x28 },
} source datasheet(page: 1, table: "fixture")
facet fx_i2c_t2 {
    mpn: "FX-I2C_T2", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sda: { pads: [1], kind: signal, drive: open_drain, c_pin: 0pF..=10pF }, scl: { pads: [2], kind: signal, input: true, c_pin: 0pF..=10pF }, a0: { pads: [3], kind: signal, input: true } },
    i2c_target: { addr: 0x28, strap: { a0: 1 } },
} source datasheet(page: 1, table: "fixture")
facet fx_spi_c {
    mpn: "FX-SPI_C", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sck: { pads: [1], kind: signal, drive: push_pull }, mosi: { pads: [2], kind: signal, drive: push_pull }, miso: { pads: [3], kind: signal, input: true, vih_min: 2.0V }, cs0: { pads: [4], kind: signal, drive: push_pull }, cs1: { pads: [5], kind: signal, drive: push_pull } },
    af: { sck: ["spi1.sck"], mosi: ["spi1.mosi"], miso: ["spi1.miso"] },
} source datasheet(page: 1, table: "fixture")
facet fx_spi_m0 {
    mpn: "FX-SPI_M0", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sck: { pads: [1], kind: signal, input: true }, sdi: { pads: [2], kind: signal, input: true }, sdo: { pads: [3], kind: signal, drive: tri_state, voh_min: 2.4V }, cs_n: { pads: [4], kind: signal, input: true } },
    spi: { mode: 0 },
} source datasheet(page: 1, table: "fixture")
facet fx_spi_m3 {
    mpn: "FX-SPI_M3", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sck: { pads: [1], kind: signal, input: true }, sdi: { pads: [2], kind: signal, input: true }, sdo: { pads: [3], kind: signal, drive: tri_state, voh_min: 2.4V }, cs_n: { pads: [4], kind: signal, input: true } },
    spi: { mode: 3 },
} source datasheet(page: 1, table: "fixture")
facet fx_spi_m0_18 {
    mpn: "FX-SPI_M0_18", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { sck: { pads: [1], kind: signal, input: true }, sdi: { pads: [2], kind: signal, input: true }, sdo: { pads: [3], kind: signal, drive: tri_state, voh_min: 1.35V }, cs_n: { pads: [4], kind: signal, input: true } },
    spi: { mode: 0 },
} source datasheet(page: 1, table: "fixture")
// programmable parts
facet fx_fpga {
    mpn: "FX-FPGA", maker: "fixture", class: fpga, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { b0_1: { pads: [1], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, bank: bank0 }, b0_2: { pads: [2], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, bank: bank0 }, vccio0_a: { pads: [3], kind: power_in, bank: bank0 }, vccio0_b: { pads: [4], kind: power_in, bank: bank0 }, gnd: { pads: [5], kind: ground } },
    io_standards: { bank0: [ { vccio: 1.8V, standards: [LVCMOS18] }, { vccio: 2.5V, standards: [LVCMOS25] }, { vccio: 3.3V, standards: [LVCMOS33] } ] },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_rg {
    mpn: "FX-MCU_RG", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, vdda: { pads: [2], kind: power_in }, gnd: { pads: [3], kind: ground } },
    rail_groups: { vdd: [vdd, vdda] },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_af {
    mpn: "FX-MCU_AF", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { pb9: { pads: [1], kind: signal }, pb7: { pads: [2], kind: signal }, pa7: { pads: [3], kind: signal } },
    af: { pb9: ["i2c1.sda", "tim4.ch4", "can1.tx"], pb7: ["i2c1.sda", "gpio.out"], pa7: ["spi1.mosi"] },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_err {
    mpn: "FX-MCU_ERR", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { pa0: { pads: [1], kind: analog }, pa1: { pads: [2], kind: analog } },
    af: { pa0: ["adc1.in1"], pa1: ["adc1.in2"] },
    silicon_rev: [a, b],
    errata: { fx_e1: { revs: [a], trigger: "pa0 as adc1.in1", consequence: "adc1.in1 offset outside the facet band" } },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_swd {
    mpn: "FX-MCU_SWD", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { swdio: { pads: [1], kind: signal }, swclk: { pads: [2], kind: signal }, nrst: { pads: [3], kind: signal, drive: open_drain, role: reset } },
    boot: { option_word: [nSWBOOT0, nBOOT0] },
} source datasheet(page: 1, table: "fixture")
facet fx_iso {
    mpn: "FX-ISO", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd1: { pads: [1], kind: power_in }, gnd1: { pads: [2], kind: ground }, vdd2: { pads: [3], kind: power_in }, gnd2: { pads: [4], kind: ground }, a: { pads: [5], kind: signal }, b: { pads: [6], kind: signal } },
    barrier: { sides: [gnd1, gnd2] },
} source datasheet(page: 1, table: "fixture")
// connectors, cables, mechanical features
facet fx_tc2030 {
    mpn: none, maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.tc2030,
    genders: [plug],
    positions: { swdio: { direction: bidir }, swclk: { direction: sink }, nrst: { direction: bidir } },
} source datasheet(page: 1, table: "fixture")
facet fx_usbc {
    mpn: "FX-USBC", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.usbc,
    genders: [receptacle],
    positions: { vbus: { direction: sink }, gnd: { direction: bidir }, cc1: { direction: bidir }, cc2: { direction: bidir }, dp: { direction: bidir }, dn: { direction: bidir } },
} source datasheet(page: 1, table: "fixture")
facet vin_hdr {
    mpn: "FX-VIN_HDR", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.hdr2,
    genders: [receptacle, plug],
    keying: [a],
    pin_one: left,
    positions: { 1: { current: 15A, voltage: 60V, order: normal, direction: bidir }, 2: { current: 15A, voltage: 60V, order: first, direction: bidir } },
    mate_table: { vin_hdr: [1 <-> 1, 2 <-> 2] },
} source datasheet(page: 1, table: "fixture")
facet vin_hdr_kb {
    mpn: "FX-VIN_HDR_KB", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.hdr2,
    genders: [plug],
    keying: [b],
    pin_one: left,
    positions: { 1: { current: 15A, voltage: 60V, order: normal, direction: bidir }, 2: { current: 15A, voltage: 60V, order: first, direction: bidir } },
    mate_table: { vin_hdr: [1 <-> 1, 2 <-> 2] },
} source datasheet(page: 1, table: "fixture")
facet fx_xt60 {
    mpn: "FX-XT60", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.xt60,
    genders: [receptacle, plug],
    keying: [a],
    pin_one: left,
    positions: { 1: { current: 30A, voltage: 60V, direction: bidir }, 2: { current: 30A, voltage: 60V, direction: bidir } },
    mate_table: { fx_xt60: [1 <-> 1, 2 <-> 2] },
    contact_r: 0mohm..=0mohm,
} source datasheet(page: 1, table: "fixture")
facet fx_tb4 {
    mpn: "FX-TB4", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.tb4,
    genders: [receptacle, plug],
    positions: { l1: { current: 125A }, l2: { current: 125A }, l3: { current: 125A }, n: { current: 125A }, pe: { current: 125A } },
    mate_table: { fx_tb4: [l1 <-> l1, l2 <-> l2, l3 <-> l3, n <-> n, pe <-> pe] },
} source datasheet(page: 1, table: "fixture")
facet fx_sma {
    mpn: "FX-SMA", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.sma,
    genders: [receptacle, plug],
    z0: 48ohm..=52ohm @ 1MHz..=1GHz,
    positions: { sig: { direction: bidir }, gnd: { direction: bidir } },
    mate_table: { fx_sma: [sig <-> sig, gnd <-> gnd] },
} source datasheet(page: 1, table: "fixture")
facet fx_sma2 {
    mpn: "FX-SMA2", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.sma2,
    genders: [receptacle, plug],
    positions: { sig: { direction: bidir }, gnd: { direction: bidir } },
    mate_table: { fx_sma2: [sig <-> sig, gnd <-> gnd] },
} source datasheet(page: 1, table: "fixture")
facet fx_microfit {
    mpn: "FX-MICROFIT", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.microfit,
    genders: [receptacle, plug],
    positions: { 1: { direction: bidir }, 2: { direction: bidir }, 3: { role: shield, ref: chassis }, 4: { direction: bidir } },
    mate_table: { fx_microfit: [1 <-> 1, 2 <-> 2, 3 <-> 3, 4 <-> 4] },
} source datasheet(page: 1, table: "fixture")
facet fx_cable_1p {
    mpn: "FX-CABLE_1P", maker: "fixture", class: cable, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    conductors: { pair1: { kind: pair, z_diff: 95ohm..=105ohm @ 1MHz..=1GHz, skew_per_m: 0ps..=30ps } },
    mech: { od: 4mm, min_bend_r: 20mm, mass_per_m: 20g },
} source datasheet(page: 1, table: "fixture")
facet fx_cable_2p_sh {
    mpn: "FX-CABLE_2P_SH", maker: "fixture", class: cable, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    conductors: { pair1: { kind: pair, z_diff: 95ohm..=105ohm @ 1MHz..=1GHz }, pair2: { kind: pair, z_diff: 95ohm..=105ohm @ 1MHz..=1GHz }, pair1.shield: { kind: shield, coverage: 0.9 }, pair2.shield: { kind: shield, coverage: 0.9 } },
    mech: { od: 6mm, min_bend_r: 30mm, mass_per_m: 45g },
} source datasheet(page: 1, table: "fixture")
facet fx_cable_2c_22awg {
    mpn: "FX-CABLE_2C_22AWG", maker: "fixture", class: cable, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    conductors: { red: { kind: wire, r: 52[mohm/m]..=61[mohm/m], ampacity: 0A..=7A }, black: { kind: wire, r: 52[mohm/m]..=61[mohm/m], ampacity: 0A..=7A } },
    mech: { od: 4mm, min_bend_r: 16mm, mass_per_m: 25g },
} source datasheet(page: 1, table: "fixture")
facet fx_cable_2c_12awg {
    mpn: "FX-CABLE_2C_12AWG", maker: "fixture", class: cable, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    conductors: { red: { kind: wire, r: 5.2[mohm/m]..=6.1[mohm/m], ampacity: 0A..=20A }, black: { kind: wire, r: 5.2[mohm/m]..=6.1[mohm/m], ampacity: 0A..=20A } },
    mech: { od: 8mm, min_bend_r: 40mm, mass_per_m: 90g },
} source datasheet(page: 1, table: "fixture")
facet fx_mh {
    mpn: "FX-MH", maker: "fixture", class: mounting_hole, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    feature: mounting_hole,
    d: 3.2mm,
    conductive: true,
} source datasheet(page: 1, table: "fixture")
// protective devices (source of every value: the fixture itself)
facet fx_tmd_100 {
    mpn: "FX-TMD_100", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    trip_curve: "fixture: thermal 100A, magnetic 1000A",
} source datasheet(page: 1, table: "fixture")
facet fx_mccb_10ka {
    mpn: "FX-MCCB_10KA", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { line1: { pads: [1], kind: passive }, line2: { pads: [2], kind: passive }, line3: { pads: [3], kind: passive }, load1: { pads: [4], kind: passive }, load2: { pads: [5], kind: passive }, load3: { pads: [6], kind: passive } },
    icu: 10kA,
    ics: 10kA,
} source datasheet(page: 1, table: "fixture")
facet fx_mccb_36ka {
    mpn: "FX-MCCB_36KA", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { line1: { pads: [1], kind: passive }, line2: { pads: [2], kind: passive }, line3: { pads: [3], kind: passive }, load1: { pads: [4], kind: passive }, load2: { pads: [5], kind: passive }, load3: { pads: [6], kind: passive } },
    icu: 36kA,
    ics: 36kA,
} source datasheet(page: 1, table: "fixture")
facet fx_cb_1p_main {
    mpn: "FX-CB_1P_MAIN", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { line: { pads: [1], kind: passive }, load: { pads: [2], kind: passive } },
    icu: 36kA,
    trip: [ { i: 1kA, t: 20ms..=40ms }, { i: 5kA, t: 10ms..=20ms } ],
} source datasheet(page: 1, table: "fixture")
facet fx_cb_1p_slow {
    mpn: "FX-CB_1P_SLOW", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { line: { pads: [1], kind: passive }, load: { pads: [2], kind: passive } },
    icu: 36kA,
    trip: [ { i: 1kA, t: 15ms..=30ms }, { i: 5kA, t: 10ms..=15ms } ],
} source datasheet(page: 1, table: "fixture")
facet fx_cb_1p_fast {
    mpn: "FX-CB_1P_FAST", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { line: { pads: [1], kind: passive }, load: { pads: [2], kind: passive } },
    icu: 36kA,
    trip: [ { i: 1kA, t: 2ms..=8ms }, { i: 5kA, t: 1ms..=4ms } ],
} source datasheet(page: 1, table: "fixture")
facet fx_fuse_5a_ff {
    mpn: "FX-FUSE_5A_FF", maker: "fixture", class: fuse, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    ratings: { i: 0A..=5A, v_dc_interrupt: 0V..=60V },
    trip: [ { i: 29A, t: 0.3ms..=1ms } ],
} source datasheet(page: 1, table: "fixture")
facet fx_fuse_5a_t {
    mpn: "FX-FUSE_5A_T", maker: "fixture", class: fuse, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    ratings: { i: 0A..=5A, v_dc_interrupt: 0V..=60V },
    trip: [ { i: 29A, t: 50ms..=200ms } ],
} source datasheet(page: 1, table: "fixture")
// board-study fixtures (decisions N14-C60..C74)
facet fx_usbc16 {
    mpn: "FX-USBC16", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.usbc,
    genders: [receptacle],
    positions: { a1b12: { current: 0A..=3A, voltage: 0V..=20V, direction: bidir }, a4b9: { current: 0A..=3A, voltage: 0V..=20V, direction: sink }, a5: { direction: bidir }, a6: { direction: bidir }, a7: { direction: bidir }, a8: { direction: bidir }, b1a12: { current: 0A..=3A, voltage: 0V..=20V, direction: bidir }, b4a9: { current: 0A..=3A, voltage: 0V..=20V, direction: sink }, b5: { direction: bidir }, b6: { direction: bidir }, b7: { direction: bidir }, b8: { direction: bidir }, shell: { direction: bidir } },
} source datasheet(page: 1, table: "fixture")
facet fx_hdr3 {
    mpn: "FX-HDR3", maker: "fixture", class: connector, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    family: fx.hdr3,
    genders: [plug, receptacle],
    keying: [a],
    pin_one: left,
    positions: { 1: { current: 0A..=1A, voltage: 0V..=30V, order: normal, direction: bidir }, 2: { current: 0A..=1A, voltage: 0V..=30V, order: normal, direction: bidir }, 3: { current: 0A..=1A, voltage: 0V..=30V, order: normal, direction: bidir } },
    mate_table: { fx_hdr3: [1 <-> 1, 2 <-> 2, 3 <-> 3] },
} source datasheet(page: 1, table: "fixture")
facet fx_sw2 {
    mpn: "FX-SW2", maker: "fixture", class: switch, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    r_on: 0mohm..=100mohm,
    ratings: { i: 0mA..=50mA, v: 0V..=12V },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_pu {
    mpn: "FX-MCU_PU", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, pa0: { pads: [3], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, reset: high_z, pull_up: 30kohm..=50kohm } },
    power_states: { run: { vdd: 5mA..=10mA } },
    ratings: { vdd: { operating: 3.0V..=3.6V, abs_max: -0.3V..=4.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_diode {
    mpn: "FX-DIODE", maker: "fixture", class: diode, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    ratings: { i_f: { abs_max: 0A..=1A }, v_r: { abs_max: 0V..=30V } },
    models: { forward: pwl(a -> k, [ { i: 1mA, v: 0.15V..=0.25V }, { i: 100mA, v: 0.3V..=0.4V }, { i: 1A, v: 0.4V..=0.5V } ]) },
} source datasheet(page: 1, table: "fixture")
facet fx_reg5 {
    mpn: "FX-REG5", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out, v: 5.0V +/- 2% }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 5.4V..=12V }, out: { i_max: 0mA..=500mA } },
} source datasheet(page: 1, table: "fixture")
facet fx_avr {
    mpn: "FX-AVR", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vcc: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, pb3: { pads: [3], kind: signal, input: true, role: reset, reset: pull_up }, pa4: { pads: [4], kind: signal, reset: high_z }, pa5: { pads: [5], kind: signal, reset: high_z }, pa6: { pads: [6], kind: signal, reset: high_z } },
    af: { pa4: ["spi.sck"], pa5: ["usart1.rx", "spi.miso"], pa6: ["usart1.tx", "spi.mosi"] },
    power_states: { run: { vcc: 2mA..=8mA } },
    ratings: { vcc: { operating: 1.8V..=5.5V, abs_max: -0.5V..=6.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_sr {
    mpn: "FX-SR", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, q0: { pads: [3], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V } },
    power_states: { run: { vdd: 0mA..=1mA } },
    ratings: { vdd: { operating: 2.0V..=5.5V, abs_max: -0.5V..=7.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_sr_rst {
    mpn: "FX-SR_RST", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, q0: { pads: [3], kind: signal, drive: push_pull, voh_min: 2.4V, vol_max: 0.4V, reset: low } },
    power_states: { run: { vdd: 0mA..=1mA } },
    ratings: { vdd: { operating: 2.0V..=5.5V, abs_max: -0.5V..=7.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_ldo_env {
    mpn: "FX-LDO_ENV", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 2.7V..=5.5V, abs_max: -0.3V..=6.5V } },
    regulator: { kind: linear, v_out: 3.3V +/- 2%, i_max: 0mA..=150mA, dropout: 0mV..=250mV, i_q: 20uA..=60uA, c_out: 1uF..=22uF, esr: 5mohm..=500mohm },
} source datasheet(page: 1, table: "fixture")
facet fx_buck_async {
    mpn: "FX-BUCK_ASYNC", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, sw: { pads: [2], kind: power_out }, fb: { pads: [3], kind: analog, input: true }, gnd: { pads: [4], kind: ground } },
    ratings: { in: { operating: 7V..=40V, abs_max: -0.3V..=45V } },
    regulator: { kind: switching, v_out: 5.0V +/- 2%, i_max: 0mA..=1A, eta: 0.80..=0.90 },
} source datasheet(page: 1, table: "fixture")
facet fx_diode_cc {
    mpn: "FX-DIODE_CC", maker: "fixture", class: diode, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a1: { pads: [1], kind: passive }, a2: { pads: [2], kind: passive }, k: { pads: [3], kind: passive } },
    elements: [a1 <-> k, a2 <-> k],
    ratings: { i_f: { abs_max: 0mA..=200mA }, v_r: { abs_max: 0V..=30V } },
    models: { forward: pwl(a -> k, [ { i: 1mA, v: 0.15V..=0.25V }, { i: 100mA, v: 0.3V..=0.4V }, { i: 200mA, v: 0.4V..=0.5V } ]) },
} source datasheet(page: 1, table: "fixture")
facet fx_rn4 {
    mpn: "FX-RN4", maker: "fixture", class: resistor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive }, p3: { pads: [3], kind: passive }, p4: { pads: [4], kind: passive }, p5: { pads: [5], kind: passive }, p6: { pads: [6], kind: passive }, p7: { pads: [7], kind: passive }, p8: { pads: [8], kind: passive } },
    elements: [p1 <-> p8, p2 <-> p7, p3 <-> p6, p4 <-> p5],
    r: 22ohm +/- 5%,
    ratings: { p: 0W..=62.5mW },
} source datasheet(page: 1, table: "fixture")
facet fx_nfet_ls {
    mpn: "FX-NFET_LS", maker: "fixture", class: fet, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { g: { pads: [1], kind: signal, input: true }, s: { pads: [2], kind: passive }, d: { pads: [3], kind: passive } },
    pin_roles: { gate: g, drain: d, source: s },
    switching: { rds_on: { vgs: 1.2V, at_25degc: 1ohm..=5ohm }, v_th: 0.5V..=1.0V, qg: 0nC..=1nC },
    ratings: { g: { abs_max: -8V..=8V }, d: { abs_max: -0.3V..=20V } },
} source datasheet(page: 1, table: "fixture")
facet fx_mcu_uart {
    mpn: "FX-MCU_UART", maker: "fixture", class: mcu, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, pa10: { pads: [3], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V, reset: high_z, pull_up: 30kohm..=50kohm } },
    af: { pa10: ["usart1.rx"] },
    power_states: { run: { vdd: 5mA..=10mA } },
    ratings: { vdd: { operating: 3.0V..=3.6V, abs_max: -0.3V..=4.0V } },
} source datasheet(page: 1, table: "fixture")
// ~PHFFRPS: FET gate-drive rows (N14-C86), pair rows (N14-C87), two-terminal voltage ratings (N14-C88),
// internal nodes (N14-C89), regulator input load (N14-C90), ramping rail (N14-C91), analog contention (N14-C92)
facet fx_pfet_std {
    mpn: "FX-PFET_STD", maker: "fixture", class: fet, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { g: { pads: [1], kind: signal, input: true }, s: { pads: [2], kind: passive }, d: { pads: [3], kind: passive } },
    pin_roles: { gate: g, drain: d, source: s },
    switching: { channel: .p, rds_on: [ { vgs: 2.5V, at_25degc: 400mohm..=800mohm }, { vgs: 10V, at_25degc: 20mohm..=40mohm } ], v_th: 1.0V..=2.0V, qg: 0nC..=10nC },
    ratings: { vgs: { pins: [g, s], abs_max: -20V..=20V } },
} source datasheet(page: 1, table: "fixture")
facet fx_pfet_ll {
    mpn: "FX-PFET_LL", maker: "fixture", class: fet, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { g: { pads: [1], kind: signal, input: true }, s: { pads: [2], kind: passive }, d: { pads: [3], kind: passive } },
    pin_roles: { gate: g, drain: d, source: s },
    switching: { channel: .p, rds_on: [ { vgs: 2.5V, at_25degc: 40mohm..=80mohm }, { vgs: 4.5V, at_25degc: 20mohm..=40mohm } ], v_th: 0.5V..=1.0V, qg: 0nC..=10nC },
    ratings: { vgs: { pins: [g, s], abs_max: -12V..=12V } },
} source datasheet(page: 1, table: "fixture")
facet fx_pfet_g20 {
    mpn: "FX-PFET_G20", maker: "fixture", class: fet, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { g: { pads: [1], kind: signal, input: true }, s: { pads: [2], kind: passive }, d: { pads: [3], kind: passive } },
    pin_roles: { gate: g, drain: d, source: s },
    switching: { channel: .p, rds_on: { vgs: 10V, at_25degc: 20mohm..=40mohm }, v_th: 1.0V..=2.5V, qg: 0nC..=20nC },
    ratings: { vgs: { pins: [g, s], abs_max: -20V..=20V }, d: { abs_max: -0.3V..=40V } },
} source datasheet(page: 1, table: "fixture")
facet fx_pfet_g30 {
    mpn: "FX-PFET_G30", maker: "fixture", class: fet, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { g: { pads: [1], kind: signal, input: true }, s: { pads: [2], kind: passive }, d: { pads: [3], kind: passive } },
    pin_roles: { gate: g, drain: d, source: s },
    switching: { channel: .p, rds_on: { vgs: 10V, at_25degc: 20mohm..=40mohm }, v_th: 1.0V..=2.5V, qg: 0nC..=20nC },
    ratings: { vgs: { pins: [g, s], abs_max: -30V..=30V }, d: { abs_max: -0.3V..=40V } },
} source datasheet(page: 1, table: "fixture")
facet fx_load5_1a {
    mpn: "FX-LOAD5_1A", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground } },
    power_states: { run: { vdd: 800mA..=1000mA } },
    ratings: { vdd: { operating: 4.5V..=5.5V, abs_max: -0.3V..=6.0V } },
} source datasheet(page: 1, table: "fixture")
facet fx_load24 {
    mpn: "FX-LOAD24", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground } },
    power_states: { run: { vdd: 10mA..=20mA } },
    ratings: { vdd: { operating: 18V..=30V, abs_max: -0.3V..=36V } },
} source datasheet(page: 1, table: "fixture")
facet fx_core18 {
    mpn: "FX-CORE18", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vcore: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground } },
    power_states: { run: { vcore: 1mA..=5mA } },
    ratings: { vcore: { operating: 1.62V..=1.98V, abs_max: -0.3V..=2.1V } },
} source datasheet(page: 1, table: "fixture")
facet fx_cap_10u_6v3 {
    mpn: "FX-CAP_10U_6V3", maker: "fixture", class: capacitor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    c: 10uF +/- 10%,
    ratings: { v: { abs_max: 0V..=6.3V } },
} source datasheet(page: 1, table: "fixture")
facet fx_cap_10u_25v {
    mpn: "FX-CAP_10U_25V", maker: "fixture", class: capacitor, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { p1: { pads: [1], kind: passive }, p2: { pads: [2], kind: passive } },
    c: 10uF +/- 10%,
    ratings: { v: { abs_max: 0V..=25V } },
} source datasheet(page: 1, table: "fixture")
facet fx_tvs_sa5 {
    mpn: "FX-TVS_SA5", maker: "fixture", class: tvs, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    v_clamp: { i: 10A, v: 6.4V..=9.2V },
    ratings: { v_r: { abs_max: 0V..=5V }, i_pp: { abs_max: 0A..=40A, t_pulse: 1ms } },
} source datasheet(page: 1, table: "fixture")
facet fx_tvs_sa15 {
    mpn: "FX-TVS_SA15", maker: "fixture", class: tvs, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { a: { pads: [1], kind: passive }, k: { pads: [2], kind: passive } },
    v_clamp: { i: 10A, v: 16.7V..=24.4V },
    ratings: { v_r: { abs_max: 0V..=15V }, i_pp: { abs_max: 0A..=16A, t_pulse: 1ms } },
} source datasheet(page: 1, table: "fixture")
facet fx_nfet_so8 {
    mpn: "FX-NFET_SO8", maker: "fixture", class: fet, package: "SO-8", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { s1: { pads: [1], kind: passive }, s2: { pads: [2], kind: passive }, s3: { pads: [3], kind: passive }, g: { pads: [4], kind: signal, input: true }, d1: { pads: [5], kind: passive }, d2: { pads: [6], kind: passive }, d3: { pads: [7], kind: passive }, d4: { pads: [8], kind: passive } },
    paths: [ { a: d1, b: s1, gate: g }, { join: [d1, d2, d3, d4] }, { join: [s1, s2, s3] } ],   // 7.3b: `join` rows replace `internal_nodes` (decision N14-C109)
    pin_roles: { gate: g, drain: d1, source: s1 },
    switching: { rds_on: { vgs: 1.8V, at_25degc: 20mohm..=40mohm }, v_th: 0.5V..=1.0V, qg: 0nC..=10nC },
} source datasheet(page: 1, table: "fixture")
facet fx_reg5_100 {
    mpn: "FX-REG5_100", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 6V..=15V, abs_max: -0.3V..=18V } },
    regulator: { kind: linear, v_out: 5.0V +/- 2%, i_max: 0mA..=100mA, dropout: 0mV..=500mV, i_q: 20uA..=60uA },
} source datasheet(page: 1, table: "fixture")
facet fx_reg5_200 {
    mpn: "FX-REG5_200", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 6V..=15V, abs_max: -0.3V..=18V } },
    regulator: { kind: linear, v_out: 5.0V +/- 2%, i_max: 0mA..=200mA, dropout: 0mV..=500mV, i_q: 20uA..=60uA },
} source datasheet(page: 1, table: "fixture")
facet fx_reg33_lin {
    mpn: "FX-REG33_LIN", maker: "fixture", class: regulator, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { in: { pads: [1], kind: power_in }, out: { pads: [2], kind: power_out }, gnd: { pads: [3], kind: ground } },
    ratings: { in: { operating: 4.0V..=6.0V, abs_max: -0.3V..=6.5V } },
    regulator: { kind: linear, v_out: 3.3V +/- 2%, i_max: 0mA..=150mA, dropout: 0mV..=300mV, i_q: 20uA..=60uA },
} source datasheet(page: 1, table: "fixture")
facet fx_in_rail {
    mpn: "FX-IN_RAIL", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { vdd: { pads: [1], kind: power_in }, gnd: { pads: [2], kind: ground }, i: { pads: [3], kind: signal, input: true, vih_min: 2.0V, vil_max: 0.8V } },
    power_states: { run: { vdd: 0mA..=1mA } },
    ratings: { vdd: { operating: 3.0V..=3.6V, abs_max: -0.3V..=4.0V }, i: { abs_max: { lo: -0.3V, hi: 0.3V, hi_from: vdd } } },
} source datasheet(page: 1, table: "fixture")
facet fx_opamp_out {
    mpn: "FX-OPAMP_OUT", maker: "fixture", class: opamp, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { out: { pads: [1], kind: analog, drive: push_pull } },
} source datasheet(page: 1, table: "fixture")
facet fx_ain {
    mpn: "FX-AIN", maker: "fixture", class: ic, package: "FX", origin: .vendor, author: "t43",
    document: { name: "docs/fx.pdf", rev: "1", sha256: generated }, reviewed: { by: "slice", on: "2026-11-15" },
    pins: { i: { pads: [1], kind: analog, input: true, abs_max: -0.3V..=3.6V } },
} source datasheet(page: 1, table: "fixture")
```

### C10001 construct_outside_tier (cuprite)

Rule: Tier gate (7.21, decision Q153): a construct of a later tier than the compiler implements is refused at parse, never ignored; `pcb_intent` is v0.5 and the workspace pins cuprite v0.

```toml
# case: conformance/cuprite/C10001_construct_outside_tier/
schema = 1
code = "C10001"
slug = "construct_outside_tier"
emitter = "cuprite"
stage = 1
[[refuse]]
at = "src/board.cup:9:3"
message_contains = ["pcb_intent", "v0.5"]
witness = { construct = "pcb_intent", tier = "v0.5" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
  pcb_intent {
    length_group g1 { nets: [n], max: 50mm }
  }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
}
```

### C50101 unconnected_pin (cuprite)

Rule: E1: every pin is connected, marked `no_connect`, or covered by an `unused` policy.

```toml
# case: conformance/cuprite/C50101_unconnected_pin/
schema = 1
code = "C50101"
slug = "unconnected_pin"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["connected to nothing", "unused"]
witness = { pin = "o", part = "a" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: generic.gpio_out;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: generic.gpio_out;
  unused { a.o }: nc;
}
```

### C50102 dnc_connected (cuprite)

Rule: E1: a `dnc` (do not connect) pin floats; connecting it to a net is refused.

```toml
# case: conformance/cuprite/C50102_dnc_connected/
schema = 1
code = "C50102"
slug = "dnc_connected"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:32"
message_contains = ["dnc1", "Disconnect it"]
witness = { pin = "dnc1", part = "u", net = "n" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u: fx_dnc;
  part c: fx_in;
  net n: push_pull { u.o, c.i, u.dnc1 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u: fx_dnc;
  part c: fx_in;
  net n: push_pull { u.o, c.i }
}
```

### C50201 undriven_input (cuprite)

Rule: E2: every signal net with a non-`analog` input member has a driver in every mode, and every `safe` net (7.3) is at its off level in `firmware_absent` (a supervised wired-AND enable net passes by its CU-B2 exception instead), which no waiver admits.

```toml
# case: conformance/cuprite/C50201_undriven_input/
schema = 1
code = "C50201"
slug = "undriven_input"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:7"
message_contains = ["n", "run", "floating_ok"]
witness = { net = "n", mode = "run" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part b: fx_in;
  part c: fx_in;
  net n: push_pull { b.i, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: generic.gpio_out;
  part b: fx_in;
  part c: fx_in;
  net n: push_pull { a.o, b.i, c.i }
}
```

### C50301 driver_contention (cuprite)

Rule: E3: no two drivers on one net can be enabled at differing levels unless the net states `arbitrated_by <party>`.

```toml
# case: conformance/cuprite/C50301_driver_contention/
schema = 1
code = "C50301"
slug = "driver_contention"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:7"
message_contains = ["a.o", "b.o", "arbitrated_by"]
witness = { a = "a.o", b = "b.o", net = "n" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: generic.gpio_out;
  part b: generic.gpio_out;
  part c: fx_in;
  net n: push_pull { a.o, b.o, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: generic.gpio_out;
  part c: fx_in;
  net n: push_pull { a.o, c.i }
}
```

### C50302 pull_wrong (cuprite)

Rule: E3 (decision N14-C176, amending N14-C168): an open-drain net has at least one pull path; zero pulls are refused. Several pulls in parallel are legal while every limit that can be computed from declared facts holds: the strongest combined pull must not exceed any open-drain driver's `iol` at its `vol_max`. A net with two pulls or more whose limit is not computable from declared facts is refused by name (note `pull_sink_limit`). The supply budget and the rise time are computed too (decision N14-C179); a net with two pulls or more whose fact is missing is refused by name (notes `pull_supply_budget`, `pull_rise_time`).

```toml
# case: conformance/cuprite/C50302_pull_wrong/
schema = 1
code = "C50302"
slug = "pull_wrong"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:11:7"
message_contains = ["has no pull path", "`n`"]
witness = { net = "n" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od;
  part c: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_od_sink;
  part c: fx_in;
  part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_p2: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_p1.p1, r_p2.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: open_drain { d.o, c.i, r_p1.p2, r_p2.p2 }
}
```

### C50401 supply_back_fed (cuprite)

Rule: E4: every power net has exactly one source; a rail fed from two sources is refused in v0 (multi-source rails are v0.5, CU-N1).

```toml
# case: conformance/cuprite/C50401_supply_back_fed/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:8"
message_contains = ["v3v3", "exactly one source"]
witness = { rail = "v3v3", n = "2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }
  rail v3v3 from j1.vin { j2.vin, ld.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, ld.gnd }
  rail v3v3 from j1.vin { ld.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50402 supply_pin_unfed (cuprite)

Rule: E4: every `power_in` pin sits on a rail.

```toml
# case: conformance/cuprite/C50402_supply_pin_unfed/
schema = 1
code = "C50402"
slug = "supply_pin_unfed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:27"
message_contains = ["vdd", "ld", "Connect it to a rail"]
witness = { pin = "vdd", part = "ld" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load;
  part r1: generic.resistor { r: 10ohm +/- 1% ~ norm(3sigma), size: 0603 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, ld.gnd }
  rail v3v3 from j1.vin { r1.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net vl: analog { r1.p2, ld.vdd }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, ld.gnd }
  rail v3v3 from j1.vin { ld.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage (cuprite)

Rule: E5: every pin voltage enclosure lies inside `operating` and `abs_max` at every case point, the `supply_event` axis included; a 58 V event on a rail whose only element is the 35 V `c_bus` has no clamp.

```toml
# case: conformance/cuprite/C50501_pin_voltage/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:28"
message_contains = ["c_bus", "abs_max", "clamp"]
witness = { pin = "c_bus.p1", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board esc_a rev r1 {
  boundary { temp_amb: -20degC..=50degC source "product spec 4.2" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "events listed in supply_event"),
                               supply_event from tables.fx_events [load_dump_58v] }
  ref gnd: ground { vin.gnd, c_bus.p2 }
  rail vbus from vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board esc_a rev r1 {
  boundary { temp_amb: -20degC..=50degC source "product spec 4.2" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_63v;
  port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "events listed in supply_event"),
                               supply_event from tables.fx_events [load_dump_58v] }
  ref gnd: ground { vin.gnd, c_bus.p2 }
  rail vbus from vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50601 current_rating (cuprite)

Rule: E6: the current enclosure through every element and pin lies inside its rating in every mode; `fx_load` draws 60mA..=80mA in `run`, above the 50mA rating of `fx_reg50`.

```toml
# case: conformance/cuprite/C50601_current_rating/
schema = 1
code = "C50601"
slug = "current_rating"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "run", "rating"]
witness = { element = "u1.out", mode = "run" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg50;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50701 dissipation (cuprite)

Rule: E7 (v0.5): with `ref .pad`, `limit.hi + P.hi / theta_jp.lo <= t_j_max.lo` at the part's `part_temp` row; fixture `fx_buck`: `P` 0W..=1.5W in `run`, `theta_jp` 0.05[W/K], `t_j_max` 125degC, so 100degC + 30K = 130degC is refused and 90degC + 30K = 120degC passes. No fluorite system is in the workspace, so the row's absence code is tolerated.

```toml
# case: conformance/cuprite/C50701_dissipation/
schema = 1
code = "C50701"
slug = "dissipation"
emitter = "cuprite"
stage = 5
also_allow = ["C53905"]
[[refuse]]
at = "src/board.cup:15:3"
message_contains = ["u1", "run", "part_temp"]
witness = { part = "u1", mode = "run" }
[accept]
allow = ["C53905"]
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_buck;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  require part_temp u1: <= 100degC ref .pad source "u1 pad limit, authored";
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_buck;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  require part_temp u1: <= 90degC ref .pad source "u1 pad limit, authored";
}
```

### C50702 junction_rise_unbounded (cuprite)

Rule: E7 (v0.5), second code: a part with a junction limit carries a facet `theta_jp`, a `ref .junction` row, or the waiver `theta_jp_unwaived`; fixture `fx_ldo_nojp` states `t_j_max` and no `theta_jp`, `fx_ldo_jp` adds `theta_jp`.

```toml
# case: conformance/cuprite/C50702_junction_rise_unbounded/
schema = 1
code = "C50702"
slug = "junction_rise_unbounded"
emitter = "cuprite"
stage = 5
also_allow = ["C53905"]
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "theta_jp"]
witness = { part = "u1" }
[accept]
allow = ["C53905"]
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_ldo_nojp;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  require part_temp u1: <= 85degC ref .pad source "u1 pad limit, authored";
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_ldo_jp;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  require part_temp u1: <= 85degC ref .pad source "u1 pad limit, authored";
}
```

### C50801 logic_level (cuprite)

Rule: E8: a driver's `voh_min`/`vol_max` meets the receiver's `vih_min`/`vil_max` at the same corner; fixture `fx_out18` (1.8 V logic, `voh_min` 1.35V) cannot drive `fx_in` (`vih_min` 2.0V).

```toml
# case: conformance/cuprite/C50801_logic_level/
schema = 1
code = "C50801"
slug = "logic_level"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:7"
message_contains = ["voh_min", "vih_min", "level shifter"]
witness = { a = "a.o", b = "b.i" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out18;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
}
```

### C50901 missing_parasitic (cuprite)

Rule: E9 (v0.5): every check that needs a parasitic has it declared or derived from `pcb_extract`; the E10 rise time of `sda1` needs its bus capacitance.

```toml
# case: conformance/cuprite/C50901_missing_parasitic/
schema = 1
code = "C50901"
slug = "missing_parasitic"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:15:7"
message_contains = ["sda1", "parasitic", "pcb_extract"]
witness = { net = "sda1" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

### C51001 bus_conflict (cuprite)

Rule: E10: no two targets of one I2C bus share an address derived from their `strap` nets; fixture `fx_i2c_t2` is `{ addr: 0x28, strap: { a0: 1 } }`, so two `a0` pulled to `gnd` collide at 0x28.

```toml
# case: conformance/cuprite/C51001_bus_conflict/
schema = 1
code = "C51001"
slug = "bus_conflict"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:21:7"
message_contains = ["0x28", "u3", "u4", "Change a strap"]
witness = { bus = "i2c1", addr = "0x28", a = "u3", b = "u4" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t2;
  part u4: fx_i2c_t2;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_a3: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_a4: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, r_a3.p2, r_a4.p2 }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, u4.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, u4.scl, r_scl.p2 }
  net u3_addr: strap { u3.a0, r_a3.p1 }
  net u4_addr: strap { u4.a0, r_a4.p1 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_a3: Probe { net: u3_addr, class: .pad, side: .top }
  testpoint tp_a4: Probe { net: u4_addr, class: .pad, side: .top }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t2;
  part u4: fx_i2c_t2;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_a3: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_a4: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, r_a3.p2 }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1, r_a4.p2 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, u4.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, u4.scl, r_scl.p2 }
  net u3_addr: strap { u3.a0, r_a3.p1 }
  net u4_addr: strap { u4.a0, r_a4.p1 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_a3: Probe { net: u3_addr, class: .pad, side: .top }
  testpoint tp_a4: Probe { net: u4_addr, class: .pad, side: .top }
}
```

### C51002 bus_rise_time_slow (cuprite)

Rule: E10: the 30%-70% rise time `0.8473 R C` of every net of an I2C bus is at most the bus mode's limit (fixture `fx_i2c_c`: mode `fast`, 300ns); with 10kohm +/- 1% and the bus total of 15pF..=60pF (trace plus two 10pF pins) `sda1` rises in up to 0.8473 x 10.1kohm x 60pF = 513ns, with 2.2kohm in up to 113ns.

```toml
# case: conformance/cuprite/C51002_bus_rise_time_slow/
schema = 1
code = "C51002"
slug = "bus_rise_time_slow"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:15:7"
message_contains = ["sda1", "rise time", "pull-up"]
witness = { bus = "i2c1", net = "sda1", mode = "fast" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 10kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

### C51003 bus_mode_mismatch (cuprite)

Rule: E10 (N14-L921): `spi.mode` is the mode or list of modes a target accepts; targets that share a select net and have no common mode are refused; targets on distinct selects with no common mode set `join:E10_spi_mode` instead; fixture `fx_spi_m0` is mode 0, `fx_spi_m3` mode 3.

```toml
# case: conformance/cuprite/C51003_bus_mode_mismatch/
schema = 1
code = "C51003"
slug = "bus_mode_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:8"
message_contains = ["u4", "u5", "CPOL"]
witness = { bus = "spi1", a = "u4", b = "u5" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_spi_c;
  part u4: fx_spi_m0;
  part u5: fx_spi_m3;
  net sck: push_pull { u2.sck as spi1.sck, u4.sck, u5.sck }
  net mosi: push_pull { u2.mosi as spi1.mosi, u4.sdi, u5.sdi }
  net miso: push_pull arbitrated_by u2 { u2.miso as spi1.miso, u4.sdo, u5.sdo }
  net cs4: push_pull { u2.cs0, u4.cs_n }
  net cs5: push_pull { u2.cs1, u5.cs_n }
  testpoint tp_sck: Probe { net: sck, class: .pad, side: .top }
  testpoint tp_mosi: Probe { net: mosi, class: .pad, side: .top }
  testpoint tp_miso: Probe { net: miso, class: .pad, side: .top }
  testpoint tp_cs4: Probe { net: cs4, class: .pad, side: .top }
  testpoint tp_cs5: Probe { net: cs5, class: .pad, side: .top }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_spi_c;
  part u4: fx_spi_m0;
  part u5: fx_spi_m0;
  net sck: push_pull { u2.sck as spi1.sck, u4.sck, u5.sck }
  net mosi: push_pull { u2.mosi as spi1.mosi, u4.sdi, u5.sdi }
  net miso: push_pull arbitrated_by u2 { u2.miso as spi1.miso, u4.sdo, u5.sdo }
  net cs4: push_pull { u2.cs0, u4.cs_n }
  net cs5: push_pull { u2.cs1, u5.cs_n }
  testpoint tp_sck: Probe { net: sck, class: .pad, side: .top }
  testpoint tp_mosi: Probe { net: mosi, class: .pad, side: .top }
  testpoint tp_miso: Probe { net: miso, class: .pad, side: .top }
  testpoint tp_cs4: Probe { net: cs4, class: .pad, side: .top }
  testpoint tp_cs5: Probe { net: cs5, class: .pad, side: .top }
}
```

### C51004 bus_level_mismatch (cuprite)

Rule: E10: the logic levels of every device on one bus are compatible; fixture `fx_spi_m0_18` drives `sdo` at 1.8 V levels (`voh_min` 1.35V) into the controller's `vih_min` 2.0V. The same pin pair is an E8 refusal on net `miso`, listed in `also_allow`.

```toml
# case: conformance/cuprite/C51004_bus_level_mismatch/
schema = 1
code = "C51004"
slug = "bus_level_mismatch"
emitter = "cuprite"
stage = 5
also_allow = ["C50801"]
[[refuse]]
at = "src/board.cup:8:8"
message_contains = ["u5", "level shifter"]
witness = { bus = "spi1", a = "u5", b = "u2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_spi_c;
  part u4: fx_spi_m0;
  part u5: fx_spi_m0_18;
  net sck: push_pull { u2.sck as spi1.sck, u4.sck, u5.sck }
  net mosi: push_pull { u2.mosi as spi1.mosi, u4.sdi, u5.sdi }
  net miso: push_pull arbitrated_by u2 { u2.miso as spi1.miso, u4.sdo, u5.sdo }
  net cs4: push_pull { u2.cs0, u4.cs_n }
  net cs5: push_pull { u2.cs1, u5.cs_n }
  testpoint tp_sck: Probe { net: sck, class: .pad, side: .top }
  testpoint tp_mosi: Probe { net: mosi, class: .pad, side: .top }
  testpoint tp_miso: Probe { net: miso, class: .pad, side: .top }
  testpoint tp_cs4: Probe { net: cs4, class: .pad, side: .top }
  testpoint tp_cs5: Probe { net: cs5, class: .pad, side: .top }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_spi_c;
  part u4: fx_spi_m0;
  part u5: fx_spi_m0;
  net sck: push_pull { u2.sck as spi1.sck, u4.sck, u5.sck }
  net mosi: push_pull { u2.mosi as spi1.mosi, u4.sdi, u5.sdi }
  net miso: push_pull arbitrated_by u2 { u2.miso as spi1.miso, u4.sdo, u5.sdo }
  net cs4: push_pull { u2.cs0, u4.cs_n }
  net cs5: push_pull { u2.cs1, u5.cs_n }
  testpoint tp_sck: Probe { net: sck, class: .pad, side: .top }
  testpoint tp_mosi: Probe { net: mosi, class: .pad, side: .top }
  testpoint tp_miso: Probe { net: miso, class: .pad, side: .top }
  testpoint tp_cs4: Probe { net: cs4, class: .pad, side: .top }
  testpoint tp_cs5: Probe { net: cs5, class: .pad, side: .top }
}
```

### C51101 bank_rule (cuprite)

Rule: E11 (v0.5): every pin of one FPGA IO bank shares that bank's VCCIO rail; fixture `fx_fpga` bank 0 has two VCCIO pins, `vccio0_a` and `vccio0_b`.

```toml
# case: conformance/cuprite/C51101_bank_rule/
schema = 1
code = "C51101"
slug = "bank_rule"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:27"
message_contains = ["bank0", "fpga", "VCCIO"]
witness = { bank = "bank0", part = "fpga" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in;
  part b: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 2.4Vdc..=2.6Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, fpga.gnd }
  rail v3v3 from j1.vin { fpga.vccio0_a }
  rail v2v5 from j2.vin { fpga.vccio0_b }
  testpoint tp_2v5: Probe { net: v2v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n1: push_pull { fpga.b0_1, a.i }
  net n2: push_pull { fpga.b0_2, b.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in;
  part b: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, fpga.gnd }
  rail v3v3 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n1: push_pull { fpga.b0_1, a.i }
  net n2: push_pull { fpga.b0_2, b.i }
}
```

### C51102 io_standard_illegal (cuprite)

Rule: E11 (v0.5): each port's IO standard, read from galena's `interface` carry, is legal at its bank's VCCIO; `LVCMOS33` is not legal on a 1.8 V bank.

```toml
# case: conformance/cuprite/C51102_io_standard_illegal/
schema = 1
code = "C51102"
slug = "io_standard_illegal"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:15:24"
message_contains = ["LVCMOS33", "bank0"]
witness = { std = "LVCMOS33", pin = "fpga.b0_1", bank = "bank0" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/carries/carries.toml:
```toml
interface = { writer = "galena:top", ports = { led = { dir = "out", io_standard = "LVCMOS33" } } }
```
accept/carries/carries.toml:
```toml
interface = { writer = "galena:top", ports = { led = { dir = "out", io_standard = "LVCMOS18" } } }
```

refuse/src/board.cup:
```cuprite
use galena:top.interface as fpga_if;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in18;
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, fpga.gnd }
  rail v1v8 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }
  testpoint tp_1v8: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net led: push_pull { fpga_if.led, fpga.b0_1, a.i }
  unused { fpga.b0_2 }: nc;
}
```

accept/src/board.cup:
```cuprite
use galena:top.interface as fpga_if;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in18;
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, fpga.gnd }
  rail v1v8 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }
  testpoint tp_1v8: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net led: push_pull { fpga_if.led, fpga.b0_1, a.i }
  unused { fpga.b0_2 }: nc;
}
```

### C51201 ground_reference (cuprite)

Rule: E12: no net references two grounds without a `net_tie` or `bond`.

```toml
# case: conformance/cuprite/C51201_ground_reference/
schema = 1
code = "C51201"
slug = "ground_reference"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:15:7"
message_contains = ["gnd", "agnd", "bond"]
witness = { net = "n", g1 = "gnd", g2 = "agnd" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out_g;
  part b: fx_in_g;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, a.gnd }
  ref agnd: ground { b.gnd }
  rail v3v3 from j1.vin { a.vdd, b.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_agnd: Probe { net: agnd, class: .pogo, side: .bottom }
  net n: push_pull { a.o, b.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out_g;
  part b: fx_in_g;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, a.gnd, b.gnd }
  rail v3v3 from j1.vin { a.vdd, b.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net n: push_pull { a.o, b.i }
}
```

### C51301 part_facts_differ (cuprite)

Rule: E13: the facets of one identity agree on pin set and package, and `any_of` alternates share the facet `package` string and pin set (7.12); fixture `fx_reg_dsk` is a DSK package beside the DRC package of `fx_reg_drc`.

```toml
# case: conformance/cuprite/C51301_part_facts_differ/
schema = 1
code = "C51301"
slug = "part_facts_differ"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "package"]
witness = { id = "u1", what = "package" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: any_of(fx_reg_drc, fx_reg_dsk);
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: any_of(fx_reg_drc, fx_reg_drc2);
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C51401 tolerance_missing (cuprite)

Rule: E14: every value has a unit and a tolerance; no free-form strings.

```toml
# case: conformance/cuprite/C51401_tolerance_missing/
schema = 1
code = "C51401"
slug = "tolerance_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:34"
message_contains = ["2.2k", "unit", "tolerance"]
witness = { text = "\"2.2k\"" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part r1: generic.resistor { r: "2.2k", size: 0402 }
  unused { r1.p1, r1.p2 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part r1: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  unused { r1.p1, r1.p2 }: nc;
}
```

### C51501 rail_unprobed (cuprite)

Rule: E15: every rail and ground has a probe of class `.pogo` or `.pad` on one declared side.

```toml
# case: conformance/cuprite/C51501_rail_unprobed/
schema = 1
code = "C51501"
slug = "rail_unprobed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:8"
message_contains = ["v3v3", "testpoint"]
witness = { rail = "v3v3" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C51601 net_unreachable (cuprite)

Rule: E16: every programmable net (reset, enable, strap, boot) and every bus net has a testpoint or the counted waiver `assumed(net_unreachable, ..)`; fixture `fx_rst_in.nreset` is a reset input.

```toml
# case: conformance/cuprite/C51601_net_unreachable/
schema = 1
code = "C51601"
slug = "net_unreachable"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:7"
message_contains = ["imu_nrst", "programmable", "testpoint"]
witness = { net = "imu_nrst" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: generic.gpio_out;
  part u3: fx_rst_in;
  net imu_nrst: push_pull { u2.o, u3.nreset }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: generic.gpio_out;
  part u3: fx_rst_in;
  net imu_nrst: push_pull { u2.o, u3.nreset }
  testpoint tp_nrst: Probe { net: imu_nrst, class: .pad, side: .top }
}
```

### C51701 probe_bandwidth (cuprite)

Rule: E17 (v0.5): a testpoint on a timing-checked net declares `bandwidth >= k * 0.35 / t_r_min` (`k` 5 by policy default), `t_r_min` the fastest edge over both directions; on the `open_drain` net `sda1` that is the driven fall, `t_f.lo` = 12ns of `u2.sda` and `u3.sda` (not the RC rise, 27.7ns; decision N14-C93), so `tp_sda` needs at least 5 x 0.35 / 12ns = 145.8MHz.

```toml
# case: conformance/cuprite/C51701_probe_bandwidth/
schema = 1
code = "C51701"
slug = "probe_bandwidth"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:19:13"
message_contains = ["tp_sda", "sda1", "145.8MHz"]
witness = { tp = "tp_sda", net = "sda1" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 1MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 200MHz }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 200MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 200MHz }
}
```

### C51801 debug_port_blocked (cuprite)

Rule: E18 (v0.5): the debug port is reachable from one side with the enclosure fitted, read from hematite's `mech_intent` (`connector_faces`, `cutouts`, `keepouts`; `MechIntent@1`, CANON K44); here a top keepout covers `j2` and no cutout opens it.

```toml
# case: conformance/cuprite/C51801_debug_port_blocked/
schema = 1
code = "C51801"
slug = "debug_port_blocked"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:13"
message_contains = ["j2", "access cutout"]
witness = { j = "j2" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/carries/carries.toml:
```toml
mech_intent = { writer = "hematite:mount", keepouts = [ { side = "top", box = "0mm 0mm 0mm .. 40mm 30mm 25mm" } ], cutouts = [], connector_faces = [] }
```
accept/carries/carries.toml:
```toml
mech_intent = { writer = "hematite:mount", keepouts = [ { side = "top", box = "0mm 0mm 0mm .. 40mm 30mm 25mm" } ], cutouts = [ { side = "top", box = "4mm 5mm 0mm .. 16mm 15mm 25mm" } ], connector_faces = [] }
```

refuse/src/board.cup:
```cuprite
use hematite:mount.mech_intent as mech_env;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_swd;
  connector j2: fx_tc2030 { side: .top }
  net swdio: push_pull { u2.swdio, j2.swdio }
  net swclk: push_pull { u2.swclk, j2.swclk }
  boot u2 { mode: fixed -> .flash, debug: swd, reset: none }
  mech {
    outline: rect(40mm, 30mm) in frame.board source "layout rev a (authored)",
    thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
    connectors: { j2: { pose: [10mm, 10mm, 0mm] facing +z, access_box: box(12mm, 10mm, 20mm), facet: fx_tc2030@fixture } },
  }
}
```

accept/src/board.cup:
```cuprite
use hematite:mount.mech_intent as mech_env;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_swd;
  connector j2: fx_tc2030 { side: .top }
  net swdio: push_pull { u2.swdio, j2.swdio }
  net swclk: push_pull { u2.swclk, j2.swclk }
  boot u2 { mode: fixed -> .flash, debug: swd, reset: none }
  mech {
    outline: rect(40mm, 30mm) in frame.board source "layout rev a (authored)",
    thickness: 1.6mm +/- 0.16mm ~ norm(3sigma) source "fab class 2, IPC-6012",
    connectors: { j2: { pose: [10mm, 10mm, 0mm] facing +z, access_box: box(12mm, 10mm, 20mm), facet: fx_tc2030@fixture } },
  }
}
```

### C51901 step_unobservable (cuprite)

Rule: E19: every step of the bring-up plan has an observe or report channel the board exposes (LED, UART, SWO); a step that observes `board.led` needs an LED on that net.

```toml
# case: conformance/cuprite/C51901_step_unobservable/
schema = 1
code = "C51901"
slug = "step_unobservable"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/t.qz:4:5"
message_contains = ["blink", "board.led", "LED"]
witness = { step = "blink", obs = "board.led" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_out;
  part r_led: generic.resistor { r: 1kohm +/- 5% ~ norm(3sigma), size: 0402 }
  net led: push_pull { u2.o, r_led.p1 }
  unused { r_led.p2 }: nc;
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
test bringup for board {
    task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }
    step blink observe "LED blinks at 1 Hz (toggles every 500 ms)" { run blink(board.led) every 500ms budget 20us; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_led;
  part u2: fx_out;
  part r_led: generic.resistor { r: 1kohm +/- 5% ~ norm(3sigma), size: 0402 }
  net led: push_pull { u2.o, r_led.p1 }
  net led_a: analog { r_led.p2, d1.a }
  ref gnd: ground { d1.k }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
test bringup for board {
    task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }
    step blink observe "LED blinks at 1 Hz (toggles every 500 ms)" { run blink(board.led) every 500ms budget 20us; }
}
```

### C52001 injector_missing (cuprite)

Rule: E20: every bench step that injects a stimulus names an injector that the `test_access` carry holds (a testpoint with `inject:`).

```toml
# case: conformance/cuprite/C52001_injector_missing/
schema = 1
code = "C52001"
slug = "injector_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/t.qz:4:5"
message_contains = ["sda1", "stuck_low", "inject"]
witness = { step = "bus_clear_on_bench", net = "sda1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
test bus_clear_on_bench runs [twin, bench] {
    duration 1s;
    fault i2c1.sda: stuck_low after 2 for 20ms;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_i2c_c;
  part u3: fx_i2c_t;
  part r_sda: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_scl: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd }
  rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }
  net scl1: open_drain { u2.scl as i2c1.scl, u3.scl, r_scl.p2 }
  parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  parasitic scl1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
  testpoint tp_sda: Probe { net: sda1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint tp_scl: Probe { net: scl1, class: .pad, side: .top, bandwidth: 100MHz }
  testpoint inj_sda: Probe { net: sda1, class: .pad, side: .top, inject: [stuck_low] }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
test bus_clear_on_bench runs [twin, bench] {
    duration 1s;
    fault i2c1.sda: stuck_low after 2 for 20ms;
}
```

### C52101 supply_group_split (cuprite)

Rule: Facet rule (7.3, `rail_groups`): the supply pins of one rail group are powered together in every case; fixture `fx_mcu_rg` groups `vdd` and `vdda`, and two externally removable ports let one be `off` while the other is `on`.

```toml
# case: conformance/cuprite/C52101_supply_group_split/
schema = 1
code = "C52101"
slug = "supply_group_split"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:11:28"
message_contains = ["u2", "partly powered"]
witness = { group = "vdd", part = "u2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_rg;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=50mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  rail v3v3a from j2.vin { u2.vdda }
  testpoint tp_3v3a: Probe { net: v3v3a, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_rg;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd, u2.vdda }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C52201 pin_function_missing (cuprite)

Rule: Facet rule (7.3, `af`): `<pin> as <function>` must be a row of the part's `af` table; fixture `fx_mcu_af` lists `pb9: [i2c1.sda, tim4.ch4, can1.tx]` and `pa7: [spi1.mosi]`.

```toml
# case: conformance/cuprite/C52201_pin_function_missing/
schema = 1
code = "C52201"
slug = "pin_function_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:22"
message_contains = ["pb9", "spi1.mosi", "af"]
witness = { pin = "pb9", function = "spi1.mosi", part = "u2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_af;
  part b: fx_in;
  net n: push_pull { u2.pb9 as spi1.mosi, b.i }
  unused { u2.pa7, u2.pb7 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_af;
  part b: fx_in;
  net n: push_pull { u2.pa7 as spi1.mosi, b.i }
  unused { u2.pb9, u2.pb7 }: nc;
}
```

### C52202 pin_function_taken (cuprite)

Rule: Facet rule (7.3, `af`): two pins claiming one peripheral signal, or one pin claiming two functions, is refused; fixture `fx_mcu_af` lists `pb7: [i2c1.sda, gpio.out]`.

```toml
# case: conformance/cuprite/C52202_pin_function_taken/
schema = 1
code = "C52202"
slug = "pin_function_taken"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:23"
message_contains = ["i2c1.sda", "pb9", "pb7"]
witness = { sig = "i2c1.sda" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_af;
  part b: fx_in;
  part c: fx_in;
  net n1: push_pull { u2.pb9 as i2c1.sda, b.i }
  net n2: push_pull { u2.pb7 as i2c1.sda, c.i }
  unused { u2.pa7 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_af;
  part b: fx_in;
  part c: fx_in;
  net n1: push_pull { u2.pb9 as i2c1.sda, b.i }
  net n2: push_pull { u2.pb7 as gpio.out, c.i }
  unused { u2.pa7 }: nc;
}
```

### C52301 errata_triggered (cuprite)

Rule: Facet rule (7.3, `errata`): a board fact that meets an erratum trigger for any `silicon_rev` in the case set is refused; fixture `fx_mcu_err` erratum `fx_e1` (revision `a`) triggers on `pa0 as adc1.in1`.

```toml
# case: conformance/cuprite/C52301_errata_triggered/
schema = 1
code = "C52301"
slug = "errata_triggered"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:19"
message_contains = ["fx_e1", "u2", "silicon_rev"]
witness = { id = "fx_e1", part = "u2", rev = "a" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_err;
  part s: fx_vsrc;
  net n: analog { u2.pa0 as adc1.in1, s.o }
  unused { u2.pa1 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_err;
  part s: fx_vsrc;
  net n: analog { u2.pa1 as adc1.in2, s.o }
  unused { u2.pa0 }: nc;
}
```

### C52501 strap_level_ambiguous (cuprite)

Rule: A strap resistor whose tolerance band crosses a decode window of the strapped setting is refused (ERC row E25).

```toml
# case: conformance/cuprite/C52501_strap_level_ambiguous/
schema = 1
code = "C52501"
slug = "strap_level_ambiguous"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:40"
message_contains = ["r_gain", "drv.gain", "decode window"]
witness = { setting = "gain", part = "r_gain" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rh;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    part r_gain: generic.resistor { r: 47kohm +/- 5%, size: 0402 }
    net strap_gain: strap { drv.gain, r_gain.p1 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rh;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    part r_gain: generic.resistor { r: 47kohm +/- 1%, size: 0402 }
    net strap_gain: strap { drv.gain, r_gain.p1 }
}
```

### C52601 bridge_netlist_mismatch (cuprite)

Rule: A `bridge` declaration must match the netlist through the gate-driver and FET pin roles (ERC row E26).

```toml
# case: conformance/cuprite/C52601_bridge_netlist_mismatch/
schema = 1
code = "C52601"
slug = "bridge_netlist_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:14:27"
message_contains = ["br", "q[2]", "gate_lo_out[1]"]
witness = { bridge = "br", pin = "drv.gate_lo_out[1]", net = "g_bh" }
[accept]
allow = ["C50101", "C50402", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net g_bh: push_pull { drv.glb, q[2].g }
    net g_bl: push_pull { drv.ghb, q[3].g }
    net g_ch: push_pull { drv.ghc, q[4].g }
    net g_cl: push_pull { drv.glc, q[5].g }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net g_bh: push_pull { drv.ghb, q[2].g }
    net g_bl: push_pull { drv.glb, q[3].g }
    net g_ch: push_pull { drv.ghc, q[4].g }
    net g_cl: push_pull { drv.glc, q[5].g }
}
```

### C53101 usbc_cc_shared (cuprite)

Rule: Proto rule (7.6): the shipped `Usb.C.sink` proto needs one `Rd` per CC pin; two CC pins sharing one pull-down is not a sink.

```toml
# case: conformance/cuprite/C53101_usbc_cc_shared/
schema = 1
code = "C53101"
slug = "usbc_cc_shared"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:7"
message_contains = ["usb", "Rd"]
witness = { port = "usb", r = "r_rd" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part r_rd: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part u2: fx_load5;
  port usb: Usb.C.sink on fx_usbc.receptacle(6) { v_oc: 4.75Vdc..=5.25Vdc, i: 0A..=0.5A, z_src: 0ohm..=0.2ohm source "USB 2.0 host port, case fixture",
                                                  esd: { contact: 8kV, air: none } source "IEC 61000-4-2 table 1, level 4" }
  ref gnd: ground { usb.gnd, r_rd.p2, u2.gnd }
  rail v5 from usb.vbus { u2.vdd }
  net cc: analog { usb.cc1, usb.cc2, r_rd.p1 }
  unused { usb.dp, usb.dn }: nc;
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part r_rd1: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part r_rd2: generic.resistor { r: 5.1kohm +/- 1% ~ norm(3sigma), size: 0402 }
  part u2: fx_load5;
  port usb: Usb.C.sink on fx_usbc.receptacle(6) { v_oc: 4.75Vdc..=5.25Vdc, i: 0A..=0.5A, z_src: 0ohm..=0.2ohm source "USB 2.0 host port, case fixture",
                                                  esd: { contact: 8kV, air: none } source "IEC 61000-4-2 table 1, level 4" }
  ref gnd: ground { usb.gnd, r_rd1.p2, r_rd2.p2, u2.gnd }
  rail v5 from usb.vbus { u2.vdd }
  net cc1: analog { usb.cc1, r_rd1.p1 }
  net cc2: analog { usb.cc2, r_rd2.p1 }
  unused { usb.dp, usb.dn }: nc;
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53102 address_pin_open (cuprite)

Rule: Proto rule (7.6): an `I2c.target` address is derived from the strap nets its facet names; a target whose address pins sit on no strap net has no address (fixture `fx_i2c_t2`: address pin `a0`).

```toml
# case: conformance/cuprite/C53102_address_pin_open/
schema = 1
code = "C53102"
slug = "address_pin_open"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u3", "strap"]
witness = { part = "u3" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_i2c_t2;
  unused { u3.sda, u3.scl, u3.a0 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_i2c_t2;
  part r_addr: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }
  ref gnd: ground { r_addr.p2 }
  net u3_addr: strap { u3.a0, r_addr.p1 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_a: Probe { net: u3_addr, class: .pad, side: .top }
  unused { u3.sda, u3.scl }: nc;
}
```

### C53103 proto_kind_mismatch (cuprite)

Rule: Proto rule (7.2, 7.6): ports joined by a mate are faces of one proto kind; an `I2c.controller` face cannot meet a `Power.dc.in` face.

```toml
# case: conformance/cuprite/C53103_proto_kind_mismatch/
schema = 1
code = "C53103"
slug = "proto_kind_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["src.out", "main.j_vin", "I2c"]
witness = { a = "src.out", b = "main.j_vin" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/psu.cup:
```cuprite
board psu rev a {
    port out: I2c.controller on vin_hdr.plug(2) { transient: none(because: "bench supply, case fixture"), pins { sda: 1, scl: 2 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

### C53104 transient_undeclared (cuprite)

Rule: Proto rule (7.6): every external port of a board or system declares a transient (`surge`, `esd` or `transient: none(because: "..")`); a `todo` stub board is exempt.

```toml
# case: conformance/cuprite/C53104_transient_undeclared/
schema = 1
code = "C53104"
slug = "transient_undeclared"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:7:8"
message_contains = ["j1", "transient"]
witness = { port = "j1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, surge: { level: 6Vdc, duration: 1ms, z_src: 100mohm } source "cell lead hot-plug, pack ICD r1" }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53106 boot_bits_mismatch (cuprite)

Rule: Provisioning (7.3, decision Q23): the option word read back from a unit equals `board_netlist.boot`; raised by the provisioning tool from v0.5 on the read-back record, never by `lithos check`. The read-back record is the fixture carry `provision_readback`.

```toml
# case: conformance/cuprite/C53106_boot_bits_mismatch/
schema = 1
code = "C53106"
slug = "boot_bits_mismatch"
emitter = "cli"
stage = 5
[[refuse]]
at = "src/board.cup:12:3"
message_contains = ["SN0001", "nSWBOOT0", "Re-run provisioning"]
witness = { serial = "SN0001" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/carries/carries.toml:
```toml
provision_readback = { board = "cuprite:t@a", unit = "SN0001", option_word = { nSWBOOT0 = 1, nBOOT0 = 1 } }
```
accept/carries/carries.toml:
```toml
provision_readback = { board = "cuprite:t@a", unit = "SN0001", option_word = { nSWBOOT0 = 0, nBOOT0 = 1 } }
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_swd;
  connector j2: fx_tc2030 { side: .top }
  net swdio: push_pull { u2.swdio, j2.swdio }
  net swclk: push_pull { u2.swclk, j2.swclk }
  net nrst: open_drain { u2.nrst, j2.nrst }
  testpoint tp_nrst: Probe { net: nrst, class: .pad, side: .top }
  boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u2.nrst }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_swd;
  connector j2: fx_tc2030 { side: .top }
  net swdio: push_pull { u2.swdio, j2.swdio }
  net swclk: push_pull { u2.swclk, j2.swclk }
  net nrst: open_drain { u2.nrst, j2.nrst }
  testpoint tp_nrst: Probe { net: nrst, class: .pad, side: .top }
  boot u2 { mode: register(nSWBOOT0, nBOOT0, reset: 0b01) -> .flash, debug: swd, reset: u2.nrst }
}
```

### C53107 reserved_name (cuprite)

Rule: The seven obligation keywords are reserved names in board scope.

```toml
# case: conformance/cuprite/C53107_reserved_name/
schema = 1
code = "C53107"
slug = "reserved_name"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:17"
message_contains = ["progress", "reserved"]
witness = { name = "progress", object = "sense_chain" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain progress: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive]; }
}
```

### C53108 module_param_missing (cuprite)

Rule: Elaboration (7.3, 7.5): a module has no parameter defaults; an instance that omits a parameter is refused.

```toml
# case: conformance/cuprite/C53108_module_param_missing/
schema = 1
code = "C53108"
slug = "module_param_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:11:3"
message_contains = ["f1", "rc", "r_val"]
witness = { inst = "f1", module = "rc", param = "r_val" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
module rc(r_val: Resistance) {
  part r1: generic.resistor { r: r_val, size: 0402 }
  unused { r1.p1, r1.p2 }: nc;
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  inst f1 = rc();
}
```

accept/src/board.cup:
```cuprite
module rc(r_val: Resistance) {
  part r1: generic.resistor { r: r_val, size: 0402 }
  unused { r1.p1, r1.p2 }: nc;
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  inst f1 = rc(r_val: 10kohm +/- 1% ~ norm(3sigma));
}
```

### C53110 board_declaration_missing (cuprite)

Rule: 7.3 Objects: a board declares `ambient`, `derating` and at least one `power_mode`.

```toml
# case: conformance/cuprite/C53110_board_declaration_missing/
schema = 1
code = "C53110"
slug = "board_declaration_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["boundary", "derating: none"]
witness = { board = "t", what = "boundary" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
    derating: none;
    layout: none source "case fixture";
    power_mode on { }
    part a: generic.gpio_out;
    unused { a.o }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    power_mode on { }
    part a: generic.gpio_out;
    unused { a.o }: nc;
}
```

### C53109 rule_fixture_missing (cuprite)

Rule: Rule-pack load (7.5): every rule of a rule pack carries both an `expect pass` and an `expect fail` fixture.

```toml
# case: conformance/cuprite/C53109_rule_fixture_missing/
schema = 1
code = "C53109"
slug = "rule_fixture_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/org_rules.cup:1:1"
message_contains = ["cap_size_min", "org_rules", "pass"]
witness = { rule = "cap_size_min", pack = "org_rules" }
[accept]
allow = []
```

refuse/src/org_rules.cup:
```cuprite
rule cap_size_min per part(generic.capacitor) {
    require size >= 0603;
    why "org assembly rule 4: no capacitor smaller than 0603";
    expect fail { board f rev a { part c1: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 } } }
}
```

accept/src/org_rules.cup:
```cuprite
rule cap_size_min per part(generic.capacitor) {
    require size >= 0603;
    why "org assembly rule 4: no capacitor smaller than 0603";
    expect pass { board p rev a { part c1: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 1206 } } }
    expect fail { board f rev a { part c1: generic.capacitor { c: 100nF.tol(-20%, +10%) ~ uniform, dielectric: .x7r, size: 0402 } } }
}
```

### C53201 mate_gender (cuprite)

Rule: Mate check (7.2): the two halves of a mate complement in gender; two receptacles of family `fx.hdr2` do not mate.

```toml
# case: conformance/cuprite/C53201_mate_gender/
schema = 1
code = "C53201"
slug = "mate_gender"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "gender"]
witness = { m = "m1", a = "src.out", b = "main.j_vin" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.receptacle(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

### C53202 mate_family (cuprite)

Rule: Mate check (7.2): the two halves of a mate are of one connector family; fixture `fx_xt60` is family `fx.xt60`, `vin_hdr` is family `fx.hdr2`.

```toml
# case: conformance/cuprite/C53202_mate_family/
schema = 1
code = "C53202"
slug = "mate_family"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "fx.xt60", "fx.hdr2"]
witness = { m = "m1", fa = "fx.xt60", fb = "fx.hdr2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

### C53203 mate_keying (cuprite)

Rule: Mate check (7.2): the keys of the two halves admit each other; fixture `vin_hdr_kb` is key `b`, the `vin_hdr` receptacle admits key `a` only.

```toml
# case: conformance/cuprite/C53203_mate_keying/
schema = 1
code = "C53203"
slug = "mate_keying"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "key"]
witness = { m = "m1", ka = "b", kb = "a" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr_kb.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

### C53204 phase_sequence (cuprite)

Rule: Mate check (7.2, 7.9): three-phase sequences agree at every mate; `seq: .acb` meets `seq: .abc`.

```toml
# case: conformance/cuprite/C53204_phase_sequence/
schema = 1
code = "C53204"
slug = "phase_sequence"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:9:5"
message_contains = ["m1", "abc", "acb", "Swap two phases"]
witness = { m = "m1", sa = ".acb", sb = ".abc" }
[accept]
allow = []
```

refuse/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_mccb_36ka { in: 100A, trip: fx_tmd_100 }
  net l1: analog { x1.l1, q1.line1 }
  net l2: analog { x1.l2, q1.line2 }
  net l3: analog { x1.l3, q1.line3 }
  unused { x1.n, q1.load1, q1.load2, q1.load3 }: nc;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .acb,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
}
```

accept/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_mccb_36ka { in: 100A, trip: fx_tmd_100 }
  net l1: analog { x1.l1, q1.line1 }
  net l2: analog { x1.l2, q1.line2 }
  net l3: analog { x1.l3, q1.line3 }
  unused { x1.n, q1.load1, q1.load2, q1.load3 }: nc;
}
```

accept/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
}
```

### C53205 length_skew (cuprite)

Rule: Mate check (7.2): a pair's skew across its path stays inside its proto budget; fixture cable `fx_cable_1p` skews 30ps per metre, so 2m (+/- 5cm) gives up to 61.5ps against the 50ps budget and 1m (+/- 5cm) up to 31.5ps.

```toml
# case: conformance/cuprite/C53205_length_skew/
schema = 1
code = "C53205"
slug = "length_skew"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:10:5"
message_contains = ["skew", "Match the lengths"]
witness = { pair = "c1.pair1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx: fx_rx;
  port lvds: Signal.in on fx_sma2.jack(2) { kind: pair, skew: 0ps..=50ps source "receiver deskew budget, case fixture", transient: none(because: "bench supply, case fixture") }
  net s: analog { lvds.sig, rx.i }
  ref gnd: ground { lvds.gnd, rx.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/tx.cup:
```cuprite
board tx rev a {
    port out: Signal.out on fx_sma2.jack(2) { kind: pair, skew: 0ps..=50ps source "receiver deskew budget, case fixture", transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/link.cup:
```cuprite
harness link rev a {
    cable c1: fx_cable_1p { length: 2m +/- 5cm }
    port p1: Signal.in on fx_sma2.plug(2);
    port p2: Signal.out on fx_sma2.plug(2);
    route c1.pair1.a: p1.sig -> p2.sig;
    route c1.pair1.b: p1.gnd -> p2.gnd;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:tx@a as tx;
use cuprite:link@a as link;

system s rev a {
    board main: t;
    board src: tx;
    harness h: link;
    mate m1: src.out <-> h.p1;
    mate m2: h.p2 <-> main.lvds;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx: fx_rx;
  port lvds: Signal.in on fx_sma2.jack(2) { kind: pair, skew: 0ps..=50ps source "receiver deskew budget, case fixture", transient: none(because: "bench supply, case fixture") }
  net s: analog { lvds.sig, rx.i }
  ref gnd: ground { lvds.gnd, rx.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/tx.cup:
```cuprite
board tx rev a {
    port out: Signal.out on fx_sma2.jack(2) { kind: pair, skew: 0ps..=50ps source "receiver deskew budget, case fixture", transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/link.cup:
```cuprite
harness link rev a {
    cable c1: fx_cable_1p { length: 1m +/- 5cm }
    port p1: Signal.in on fx_sma2.plug(2);
    port p2: Signal.out on fx_sma2.plug(2);
    route c1.pair1.a: p1.sig -> p2.sig;
    route c1.pair1.b: p1.gnd -> p2.gnd;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:tx@a as tx;
use cuprite:link@a as link;

system s rev a {
    board main: t;
    board src: tx;
    harness h: link;
    mate m1: src.out <-> h.p1;
    mate m2: h.p2 <-> main.lvds;
}
```

### C53206 z_mismatch (cuprite)

Rule: Mate check (7.2): the impedance bands on the two sides of a mate overlap; a 75 ohm input meets a 50 ohm source.

```toml
# case: conformance/cuprite/C53206_z_mismatch/
schema = 1
code = "C53206"
slug = "z_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "impedance"]
witness = { m = "m1", za = "45ohm..=55ohm", zb = "70ohm..=80ohm" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx: fx_rx;
  port rf_in: Signal.in on fx_sma.plug(2) { kind: .rf, z_in: 70ohm..=80ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }
  net s: analog { rf_in.sig, rx.i }
  ref gnd: ground { rf_in.gnd, rx.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/gen.cup:
```cuprite
board gen rev a {
    port out: Signal.out on fx_sma.jack(2) { kind: .rf, z_src: 45ohm..=55ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:gen@a as gen;

system s rev a {
    board main: t;
    board src: gen;
    mate m1: src.out <-> main.rf_in;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx: fx_rx;
  port rf_in: Signal.in on fx_sma.plug(2) { kind: .rf, z_in: 45ohm..=55ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }
  net s: analog { rf_in.sig, rx.i }
  ref gnd: ground { rf_in.gnd, rx.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/gen.cup:
```cuprite
board gen rev a {
    port out: Signal.out on fx_sma.jack(2) { kind: .rf, z_src: 45ohm..=55ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:gen@a as gen;

system s rev a {
    board main: t;
    board src: gen;
    mate m1: src.out <-> main.rf_in;
}
```

### C53207 mate_role_mismatch (cuprite)

Rule: Mate check (7.2): a mated position joins one role on both sides, and never two faces of one direction; the plug maps `vin` to position 2 while the receptacle maps `gnd` there.

```toml
# case: conformance/cuprite/C53207_mate_role_mismatch/
schema = 1
code = "C53207"
slug = "mate_role_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "vin", "gnd"]
witness = { m = "m1", p = "1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

refuse/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 2, gnd: 1 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c_bus: cap_470u_35v;
  port j_vin: Power.dc.in on vin_hdr.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
  ref gnd: ground { j_vin.gnd, c_bus.p2 }
  rail vbus from j_vin.vin { c_bus.p1 }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/psu.cup:
```cuprite
board psu rev a {
    port out: Power.dc.out on vin_hdr.plug(2) { v_oc: 22Vdc..=26Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=12A, transient: none(because: "bench supply, case fixture"), pins { vin: 1, gnd: 2 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:psu@a as psu;

system s rev a {
    board main: t;
    board src: psu;
    mate m1: src.out <-> main.j_vin;
}
```

### C53301 shield_on_signal_ref (cuprite)

Rule: Reference check (7.7): a shield terminates to `chassis` or `pe` (here through the family `shield` position), never to a signal ground.

```toml
# case: conformance/cuprite/C53301_shield_on_signal_ref/
schema = 1
code = "C53301"
slug = "shield_on_signal_ref"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/sense_harness.cup:9:40"
message_contains = ["c1.pair1.shield", "chassis"]
witness = { s = "c1.pair1.shield", ref = "p1.gnd" }
[accept]
allow = []
```

refuse/src/sense_harness.cup:
```cuprite
harness sense_harness rev a {
    cable c1: fx_cable_2p_sh { length: 0.8m +/- 5cm }
    port p1: I2c.target on fx_microfit.receptacle(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    port p2: I2c.controller on fx_microfit.plug(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    route c1.pair1.a: p1.sda -> p2.sda;
    route c1.pair1.b: p1.gnd -> p2.gnd;
    route c1.pair2.a: p1.scl -> p2.scl;
    route c1.pair2.b: p1.gnd -> p2.gnd;
    terminate c1.pair1.shield at p1 -> p1.gnd at p2 -> open(because: "single-end drain to the source chassis");
    terminate c1.pair2.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
}
```

accept/src/sense_harness.cup:
```cuprite
harness sense_harness rev a {
    cable c1: fx_cable_2p_sh { length: 0.8m +/- 5cm }
    port p1: I2c.target on fx_microfit.receptacle(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    port p2: I2c.controller on fx_microfit.plug(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    route c1.pair1.a: p1.sda -> p2.sda;
    route c1.pair1.b: p1.gnd -> p2.gnd;
    route c1.pair2.a: p1.scl -> p2.scl;
    route c1.pair2.b: p1.gnd -> p2.gnd;
    terminate c1.pair1.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
    terminate c1.pair2.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
}
```

### C53302 reference_loop (cuprite)

Rule: Reference check (7.7): two distinct bond paths between one pair of references are a loop, printed as a path, unless `assume(reference_loop, ..)` covers it.

```toml
# case: conformance/cuprite/C53302_reference_loop/
schema = 1
code = "C53302"
slug = "reference_loop"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:16:3"
message_contains = ["gnd", "chassis", "mh1", "mh2"]
witness = { a = "gnd", b = "chassis" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part mh1: fx_mh;
  part mh2: fx_mh;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  ref chassis: chassis;
  bond gnd -> chassis at mh1;
  bond gnd -> chassis at mh2;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part mh1: fx_mh;
  part mh2: fx_mh;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  ref chassis: chassis;
  bond gnd -> chassis at mh1;
}
```

### C53303 unterminated_shield (cuprite)

Rule: Reference check (7.7): one `terminate` statement per shield states each end, bonded to a reference or `open` with a reason.

```toml
# case: conformance/cuprite/C53303_unterminated_shield/
schema = 1
code = "C53303"
slug = "unterminated_shield"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/sense_harness.cup:10:5"
message_contains = ["c1.pair2.shield", "p2", "open because"]
witness = { s = "c1.pair2.shield", end = "p2" }
[accept]
allow = []
```

refuse/src/sense_harness.cup:
```cuprite
harness sense_harness rev a {
    cable c1: fx_cable_2p_sh { length: 0.8m +/- 5cm }
    port p1: I2c.target on fx_microfit.receptacle(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    port p2: I2c.controller on fx_microfit.plug(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    route c1.pair1.a: p1.sda -> p2.sda;
    route c1.pair1.b: p1.gnd -> p2.gnd;
    route c1.pair2.a: p1.scl -> p2.scl;
    route c1.pair2.b: p1.gnd -> p2.gnd;
    terminate c1.pair1.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
    terminate c1.pair2.shield at p1 -> p1.shield;
}
```

accept/src/sense_harness.cup:
```cuprite
harness sense_harness rev a {
    cable c1: fx_cable_2p_sh { length: 0.8m +/- 5cm }
    port p1: I2c.target on fx_microfit.receptacle(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    port p2: I2c.controller on fx_microfit.plug(4) { pins { sda: 1, scl: 2, gnd: 4, shield: 3 } }
    route c1.pair1.a: p1.sda -> p2.sda;
    route c1.pair1.b: p1.gnd -> p2.gnd;
    route c1.pair2.a: p1.scl -> p2.scl;
    route c1.pair2.b: p1.gnd -> p2.gnd;
    terminate c1.pair1.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
    terminate c1.pair2.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");
}
```

### C53304 barrier_crossed (cuprite)

Rule: Reference check (7.7): a net, part or bond that joins both sides of a barrier outside its listed parts is refused.

```toml
# case: conformance/cuprite/C53304_barrier_crossed/
schema = 1
code = "C53304"
slug = "barrier_crossed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:7:8"
message_contains = ["r9", "iso1"]
witness = { what = "r9", b = "iso1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_iso;
  part r9: generic.resistor { r: 1Mohm +/- 1% ~ norm(3sigma), size: 1206 }
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd1, r9.p1 }
  ref gnd_iso: ground { j2.gnd, u5.gnd2, r9.p2 }
  rail v3v3 from j1.vin { u5.vdd1 }
  rail v5_iso from j2.vin { u5.vdd2 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_5v_iso: Probe { net: v5_iso, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_gnd_iso: Probe { net: gnd_iso, class: .pogo, side: .bottom }
  barrier iso1 { sides: [gnd, gnd_iso], v_work: 250Vrms, v_peak: 400Vpk, f: 50Hz..=60Hz, v_test: 3000Vrms for 60s,
                 grade: .reinforced, ov_category: .ii, material_group: .iiia, coating: .none, parts: [u5] }
  unused { u5.a, u5.b }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_iso;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd1 }
  ref gnd_iso: ground { j2.gnd, u5.gnd2 }
  rail v3v3 from j1.vin { u5.vdd1 }
  rail v5_iso from j2.vin { u5.vdd2 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_5v_iso: Probe { net: v5_iso, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  testpoint tp_gnd_iso: Probe { net: gnd_iso, class: .pogo, side: .bottom }
  barrier iso1 { sides: [gnd, gnd_iso], v_work: 250Vrms, v_peak: 400Vpk, f: 50Hz..=60Hz, v_test: 3000Vrms for 60s,
                 grade: .reinforced, ov_category: .ii, material_group: .iiia, coating: .none, parts: [u5] }
  unused { u5.a, u5.b }: nc;
}
```

### C53305 bond_on_insulated_finish (cuprite)

Rule: Reference check (7.7, v0.5): a `bond .. at x` whose hematite mounting datum is not conductive (`mech_intent.mounts.<x>.conductive` false) is refused.

```toml
# case: conformance/cuprite/C53305_bond_on_insulated_finish/
schema = 1
code = "C53305"
slug = "bond_on_insulated_finish"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:16:3"
message_contains = ["mh1", "conductive", "Mask the finish"]
witness = { datum = "mh1" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/carries/carries.toml:
```toml
mech_intent = { writer = "hematite:mount", mounts = { mh1 = { conductive = false, finish = "anodized" } } }
```
accept/carries/carries.toml:
```toml
mech_intent = { writer = "hematite:mount", mounts = { mh1 = { conductive = true, finish = "anodized, masked at the bond face" } } }
```

refuse/src/board.cup:
```cuprite
use hematite:mount.mech_intent as mech_env;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part mh1: fx_mh;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  ref chassis: chassis;
  bond gnd -> chassis at mh1;
}
```

accept/src/board.cup:
```cuprite
use hematite:mount.mech_intent as mech_env;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  part mh1: fx_mh;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  ref chassis: chassis;
  bond gnd -> chassis at mh1;
}
```

### C53401 interrupting_rating (cuprite)

Rule: Protection check (7.9, v0.5, `std.facility`): a device's interrupting rating `icu` covers the prospective fault current `i_fault.k3.wc.hi` derived from the `z_src` chain; fixture `fx_mccb_10ka` breaks 10kA, `fx_mccb_36ka` 36kA, and the 20mohm grid source drives more than 10kA.

```toml
# case: conformance/cuprite/C53401_interrupting_rating/
schema = 1
code = "C53401"
slug = "interrupting_rating"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:10:5"
message_contains = ["q1", "interrupting rating", "fault current"]
witness = { device = "panel.q1" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_mccb_10ka { in: 100A, trip: fx_tmd_100 }
  net l1: analog { x1.l1, q1.line1 }
  net l2: analog { x1.l2, q1.line2 }
  net l3: analog { x1.l3, q1.line3 }
  unused { x1.n, q1.load1, q1.load2, q1.load3 }: nc;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
    require q1_breaks: panel.q1.icu >= panel.q1.i_fault.k3.wc.hi;
}
```

accept/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_mccb_36ka { in: 100A, trip: fx_tmd_100 }
  net l1: analog { x1.l1, q1.line1 }
  net l2: analog { x1.l2, q1.line2 }
  net l3: analog { x1.l3, q1.line3 }
  unused { x1.n, q1.load1, q1.load2, q1.load3 }: nc;
}
```

accept/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
    require q1_breaks: panel.q1.icu >= panel.q1.i_fault.k3.wc.hi;
}
```

### C53402 ampacity (cuprite)

Rule: Protection check (7.9, 7.2): a conductor's ampacity covers the current through it; fixture `fx_cable_2c_22awg` carries 7A, below the 12A the motor port draws; `fx_cable_2c_12awg` carries 20A.

```toml
# case: conformance/cuprite/C53402_ampacity/
schema = 1
code = "C53402"
slug = "ampacity"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:10:5"
message_contains = ["c1", "ampacity"]
witness = { c = "h1.c1" }
[accept]
allow = []
```

refuse/src/pack.cup:
```cuprite
board pack rev a {
    port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 18Vdc..=25.2Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=20A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/motor_board.cup:
```cuprite
board motor_board rev a {
    port j_in: Power.dc.in on fx_xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=12A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/power_harness.cup:
```cuprite
harness power_harness rev a {
    cable c1: fx_cable_2c_22awg { length: 1.2m +/- 5cm }
    port p1: Power.dc.in on fx_xt60.receptacle(2);
    port p2: Power.dc.out on fx_xt60.plug(2);
    route c1.red: p1.vin -> p2.vin;
    route c1.black: p1.gnd -> p2.gnd;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:pack@a as pack;
use cuprite:motor_board@a as motor_board;
use cuprite:power_harness@a as power_harness;

system rover rev a {
    board src: pack;
    board motor: motor_board;
    harness h1: power_harness;
    mate m1: src.out <-> h1.p1;
    mate m2: h1.p2 <-> motor.j_in;
}
```

accept/src/pack.cup:
```cuprite
board pack rev a {
    port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 18Vdc..=25.2Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=20A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/motor_board.cup:
```cuprite
board motor_board rev a {
    port j_in: Power.dc.in on fx_xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=12A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/power_harness.cup:
```cuprite
harness power_harness rev a {
    cable c1: fx_cable_2c_12awg { length: 1.2m +/- 5cm }
    port p1: Power.dc.in on fx_xt60.receptacle(2);
    port p2: Power.dc.out on fx_xt60.plug(2);
    route c1.red: p1.vin -> p2.vin;
    route c1.black: p1.gnd -> p2.gnd;
}
```

accept/src/system.cup:
```cuprite
use cuprite:pack@a as pack;
use cuprite:motor_board@a as motor_board;
use cuprite:power_harness@a as power_harness;

system rover rev a {
    board src: pack;
    board motor: motor_board;
    harness h1: power_harness;
    mate m1: src.out <-> h1.p1;
    mate m2: h1.p2 <-> motor.j_in;
}
```

### C53403 voltage_drop (cuprite)

Rule: Protection check (7.9, 7.8): the drop along a path keeps the far port inside its band; at 8A the pack floor 18.0V less 8A x 120mohm (0.96V) less 8A x 2 x 20.5m x 6.1mohm/m (2.0V) is 15.04V, below the 16V `v_in` floor; with 2m (+/- 5cm) the cable drop is 0.2V and the port sees 16.84V.

```toml
# case: conformance/cuprite/C53403_voltage_drop/
schema = 1
code = "C53403"
slug = "voltage_drop"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:10:5"
message_contains = ["motor.j_in", "drop"]
witness = { port = "motor.j_in" }
[accept]
allow = []
```

refuse/src/pack.cup:
```cuprite
board pack rev a {
    port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 18Vdc..=25.2Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=20A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/motor_board.cup:
```cuprite
board motor_board rev a {
    port j_in: Power.dc.in on fx_xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=8A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

refuse/src/power_harness.cup:
```cuprite
harness power_harness rev a {
    cable c1: fx_cable_2c_12awg { length: 20m +/- 0.5m }
    port p1: Power.dc.in on fx_xt60.receptacle(2);
    port p2: Power.dc.out on fx_xt60.plug(2);
    route c1.red: p1.vin -> p2.vin;
    route c1.black: p1.gnd -> p2.gnd;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:pack@a as pack;
use cuprite:motor_board@a as motor_board;
use cuprite:power_harness@a as power_harness;

system rover rev a {
    board src: pack;
    board motor: motor_board;
    harness h1: power_harness;
    mate m1: src.out <-> h1.p1;
    mate m2: h1.p2 <-> motor.j_in;
}
```

accept/src/pack.cup:
```cuprite
board pack rev a {
    port out: Power.dc.out on fx_xt60.plug(2) { v_oc: 18Vdc..=25.2Vdc, z_src: 40mohm..=120mohm @ 0Hz..=10kHz, i: 0A..=20A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/motor_board.cup:
```cuprite
board motor_board rev a {
    port j_in: Power.dc.in on fx_xt60.receptacle(2) { v_oc: 18Vdc..=30Vdc, v_in: 16Vdc..=30Vdc, i: 0A..=8A, transient: none(because: "bench supply, case fixture") }
    todo;
}
```

accept/src/power_harness.cup:
```cuprite
harness power_harness rev a {
    cable c1: fx_cable_2c_12awg { length: 2m +/- 5cm }
    port p1: Power.dc.in on fx_xt60.receptacle(2);
    port p2: Power.dc.out on fx_xt60.plug(2);
    route c1.red: p1.vin -> p2.vin;
    route c1.black: p1.gnd -> p2.gnd;
}
```

accept/src/system.cup:
```cuprite
use cuprite:pack@a as pack;
use cuprite:motor_board@a as motor_board;
use cuprite:power_harness@a as power_harness;

system rover rev a {
    board src: pack;
    board motor: motor_board;
    harness h1: power_harness;
    mate m1: src.out <-> h1.p1;
    mate m2: h1.p2 <-> motor.j_in;
}
```

### C53404 coordination_overlap (cuprite)

Rule: Protection check (7.9, v0.5): an upstream and a downstream device's trip curves do not overlap at any current up to the downstream bus's `i_fault.k3.wc.hi`; fixture `fx_cb_1p_slow` overlaps the curve of `fx_cb_1p_main`, `fx_cb_1p_fast` clears below it.

```toml
# case: conformance/cuprite/C53404_coordination_overlap/
schema = 1
code = "C53404"
slug = "coordination_overlap"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/panel.cup:8:8"
message_contains = ["q1", "q2", "overlap"]
witness = { up = "q1", down = "q2" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_cb_1p_main;
  part q2: fx_cb_1p_slow;
  net l1: analog { x1.l1, q1.line }
  net bus1: analog { q1.load, q2.line }
  unused { x1.l2, x1.l3, x1.n, q2.load }: nc;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
}
```

accept/src/panel.cup:
```cuprite
board panel rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port x1: Ac3ph.in on fx_tb4.plug(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc, transient: none(because: "facility feed; the surge record is on the source port") }
  part q1: fx_cb_1p_main;
  part q2: fx_cb_1p_fast;
  net l1: analog { x1.l1, q1.line }
  net bus1: analog { q1.load, q2.line }
  unused { x1.l2, x1.l3, x1.n, q2.load }: nc;
}
```

accept/src/system.cup:
```cuprite
use cuprite:panel@a as control_panel;

system cell rev a {
    port grid: Ac3ph.out on fx_tb4.receptacle(5) { v_oc: 480Vll +/- 10%, f: 59.5Hz..=60.5Hz, scheme: .tn_s, config: .wye, seq: .abc,
                          z_src: 20mohm..=50mohm @ 60Hz,
                          surge: { level: 2kV, duration: 50us, z_src: 2ohm, waveform: .combination_1_2_50, coupling .line_to_line } source "project surge spec: IEC 61000-4-5 level 3",
                          esd: none(because: "a hand-contact test for equipment, not a facility feed") }
    board panel: control_panel;
    mate m1: grid <-> panel.x1;
}
```

### C53405 inrush_trip (cuprite)

Rule: Protection check (7.9): a device does not trip inside the inrush band of its load; fixture `fx_fuse_5a_ff` clears 29A in 0.3ms..=1ms, inside the 2ms inrush window of `vin`; `fx_fuse_5a_t` needs 50ms or more.

```toml
# case: conformance/cuprite/C53405_inrush_trip/
schema = 1
code = "C53405"
slug = "inrush_trip"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["f1", "inrush"]
witness = { device = "f1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part f1: fx_fuse_5a_ff;
  part c_bus: cap_470u_35v;
  port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=4A, inrush: 0A..=29A for 0ms..=2ms, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { vin.gnd, c_bus.p2 }
  rail vin_raw from vin.vin { f1.p1 }
  net vbus: analog { f1.p2, c_bus.p1 }
  testpoint tp_vin: Probe { net: vin_raw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part f1: fx_fuse_5a_t;
  part c_bus: cap_470u_35v;
  port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=4A, inrush: 0A..=29A for 0ms..=2ms, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { vin.gnd, c_bus.p2 }
  rail vin_raw from vin.vin { f1.p1 }
  net vbus: analog { f1.p2, c_bus.p1 }
  testpoint tp_vin: Probe { net: vin_raw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53501 at_risk (cuprite)

Rule: Lifecycle (7.12): a part whose pinned supplier row is `at_risk(ltb: <date>)` is reported in `build_report` (level `report`; `error` when `release_refuses` names `.at_risk`).

```toml
# case: conformance/cuprite/C53501_at_risk/
schema = 1
code = "C53501"
slug = "at_risk"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "at_risk", "2027-06-30"]
witness = { part = "u1", carry = "vendor.lcsc@2026-10-01" }
[accept]
allow = []
```

refuse/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "at_risk(ltb: 2027-06-30)" }, { mpn = "fx_reg_b", class = "regulators", maker = "maker_b", cost = "0.55", lifecycle = "active" } ] }
```
accept/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "at_risk(ltb: 2027-06-30)" }, { mpn = "fx_reg_b", class = "regulators", maker = "maker_b", cost = "0.55", lifecycle = "active" } ] }
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA
            rank by cost from vendor.lcsc@2026-10-01 explain;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA and lifecycle == .active
            rank by cost from vendor.lcsc@2026-10-01 explain;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53502 sole_source (cuprite)

Rule: Lifecycle (7.12): a part whose admitted members all come from one manufacturer is reported as `sole_source` (level `report`); the counted waiver `assumed(sole_source, ..)` accepts the risk.

```toml
# case: conformance/cuprite/C53502_sole_source/
schema = 1
code = "C53502"
slug = "sole_source"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:7:8"
message_contains = ["u1", "one manufacturer"]
witness = { part = "u1" }
[accept]
allow = []
```

refuse/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "active" } ] }
```
accept/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "active" } ] }
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  policy { ..std.policy, waivers: 1 }
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA
            rank by cost from vendor.lcsc@2026-10-01 explain;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  policy { ..std.policy, waivers: 1 }
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA
            rank by cost from vendor.lcsc@2026-10-01 explain
            assumed(sole_source, because: "single-source regulator accepted for the pilot lot", expires: "2027-06-30");
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53503 lifecycle_refused (cuprite)

Rule: Lifecycle (7.12): at `check --release` a part whose lifecycle state `release_refuses` names is refused, the witness naming the part and its state.

```toml
# case: conformance/cuprite/C53503_lifecycle_refused/
schema = 1
code = "C53503"
slug = "lifecycle_refused"
emitter = "cuprite"
stage = 5
verb = "check --release"
[[refuse]]
at = "src/board.cup:7:8"
message_contains = ["u1", "obsolete", "release_refuses"]
witness = { part = "u1", state = "obsolete" }
[accept]
allow = []
```

refuse/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "obsolete" }, { mpn = "fx_reg_b", class = "regulators", maker = "maker_b", cost = "0.55", lifecycle = "active" } ] }
```
accept/carries/carries.toml:
```toml
vendor_lcsc = { pinned = "2026-10-01", expires = "2027-04-01", rows = [ { mpn = "fx_reg_a", class = "regulators", maker = "maker_a", cost = "0.42", lifecycle = "obsolete" }, { mpn = "fx_reg_b", class = "regulators", maker = "maker_b", cost = "0.55", lifecycle = "active" } ] }
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  policy { ..std.policy, cuprite.release_refuses: [.obsolete] }
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA
            rank by cost from vendor.lcsc@2026-10-01 explain;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  policy { ..std.policy, cuprite.release_refuses: [.obsolete] }
  part u1 = select regulators where v_out.nominal == 3.3Vdc and i_max >= 100mA and lifecycle == .active
            rank by cost from vendor.lcsc@2026-10-01 explain;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail v5 from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_5v: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53601 bringup_order_conflict (cuprite)

Rule: Bring-up plan (7.15): an authored `bringup` block is checked against the derived order; a step that powers a rail before one it depends on is refused (`v3v3` is fed from `vbat` through `u1`).

```toml
# case: conformance/cuprite/C53601_bringup_order_conflict/
schema = 1
code = "C53601"
slug = "bringup_order_conflict"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:17:5"
message_contains = ["v3v3", "vbat", "derived"]
witness = { step = "v3v3" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  bringup {
    step unpowered;
    step v3v3;
    step vbat;
    step firmware_absent;
  }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "internal cell lead, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { u2.vdd }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  bringup {
    step unpowered;
    step vbat;
    step v3v3;
    step firmware_absent;
  }
}
```

### C53602 layout_unchecked (cuprite)

Rule: Layout (7.14, v0.5): at `check --release` a `layout_check` row that is `unproved: layout_tool(<reason>)` or absent is an open obligation, never a pass.

```toml
# case: conformance/cuprite/C53602_layout_unchecked/
schema = 1
code = "C53602"
slug = "layout_unchecked"
emitter = "cuprite"
stage = 5
verb = "check --release"
[[refuse]]
at = "src/board.cup:10:5"
message_contains = ["length_group.g1", "layout_tool"]
witness = { row = "length_group.g1" }
[accept]
allow = []
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/carries/carries.toml:
```toml
layout_check = { producer = "fx_layout@1", rows = { "length_group.g1" = "unproved: layout_tool(no_adapter)", "return_path.n" = "proved" } }
```
accept/carries/carries.toml:
```toml
layout_check = { producer = "fx_layout@1", rows = { "length_group.g1" = "proved", "return_path.n" = "proved" } }
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
  pcb_intent {
    length_group g1 { nets: [n], max: 50mm }
  }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
  pcb_intent {
    length_group g1 { nets: [n], max: 50mm }
  }
}
```

### C53602 layout_unchecked, v0 cause (cuprite)

Rule: Release (7.20): a board with no `layout:` line releases as `unchecked`, which `check --release` refuses unless the board carries the counted waiver.

```toml
# case: conformance/cuprite/C53602_layout_unchecked__no_layout_line/
schema = 1
code = "C53602"
slug = "layout_unchecked"
emitter = "cuprite"
stage = 5
verb = "check --release"
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["has no `layout:` line"]
witness = { board = "t" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part a: fx_out;
  part b: fx_in;
  net n: push_pull { a.o, b.i }
}
```

accept/src/board.cup: the refuse board with the line `  layout: none source "case fixture";` after `derating: none;`.

### C53603 layout_netlist_mismatch (cuprite)

Rule: The layout comparison (7.20): the set of (part, pad) on each KiCad net equals the set on the cuprite net; a swap left only in KiCad is refused, naming the net and its pads on both sides.

```toml
# case: conformance/cuprite/C53603_layout_netlist_mismatch/
schema = 1
code = "C53603"
slug = "layout_netlist_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["led_a", "d1", "gnd"]
witness = { net = "led_a", part = "d1" }
[accept]
allow = []
```

refuse/src/board.cup and accept/src/board.cup: the 7.19 `blink rev a` board with the line `    layout: kicad_pcb("layout/blink.kicad_pcb", origin: [100mm, 100mm]);` after `derating: none;`. refuse/layout/blink.kicad_pcb: the parity corpus file `conformance/cuprite/_fixtures/kicad/10.0/blink_led_reversed.kicad_pcb` (pads 1 and 2 of `D1` carry `led_a` and `gnd` the wrong way round). accept/layout/blink.kicad_pcb: `conformance/cuprite/_fixtures/kicad/10.0/blink.kicad_pcb`, imported from `cup export kicad blink` and placed. The corpus holds the same pair for 8.0 and 9.0.

Qualified cases of `C53603 layout_netlist_mismatch`, one per footprint note of 7.20 (`reference`, `duplicate`, `not_fitted`; decision N14-C27; the group note `no_layout_owner` has no qualified case in v0). Each is the accept workspace above with one seeded layout file of the 10.0 corpus as refuse/layout/blink.kicad_pcb: `blink_d1_renumbered.kicad_pcb` (the `Reference` of `D1` set to `D7`), `blink_d1_duplicated.kicad_pcb` (`D1` duplicated, the copy keeping its UUID) and `blink_d1_dnp.kicad_pcb` (`(attr smd dnp)` on `D1`). Each case holds the board and the two layout files; the refuse side raises exactly one `C53603` (every difference joined in its `what`), and a `duplicate` stops the connectivity comparison.

```toml
# case: conformance/cuprite/C53603_layout_netlist_mismatch__reference/
schema = 1
code = "C53603"
slug = "layout_netlist_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["d1", "D7", "reference"]
witness = { part = "d1" }
[accept]
allow = []
```

```toml
# case: conformance/cuprite/C53603_layout_netlist_mismatch__duplicate/
schema = 1
code = "C53603"
slug = "layout_netlist_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["d1", "duplicate"]
witness = { part = "d1" }
[accept]
allow = []
```

```toml
# case: conformance/cuprite/C53603_layout_netlist_mismatch__not_fitted/
schema = 1
code = "C53603"
slug = "layout_netlist_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["d1", "dnp", "not_fitted"]
witness = { part = "d1" }
[accept]
allow = []
```

### C53604 mech_layout_mismatch (cuprite)

Rule: The layout comparison (7.20): `mech { }` positions and the outline agree with the KiCad board within 0.05 mm and 0.5 degree.

```toml
# case: conformance/cuprite/C53604_mech_layout_mismatch/
schema = 1
code = "C53604"
slug = "mech_layout_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["mech.outline", "25mm"]
witness = { field = "outline" }
[accept]
allow = []
```

refuse/src/board.cup and accept/src/board.cup: the `C53603 layout_netlist_mismatch` accept board plus `    mech { outline: rect(20mm, 10mm) in frame.board source "case fixture", mount_face: .top, thickness: 1.6mm +/- 0.16mm source "case fixture" }`. refuse/layout/blink.kicad_pcb: `conformance/cuprite/_fixtures/kicad/10.0/blink_edge_25mm.kicad_pcb` (Edge.Cuts 25 mm x 10 mm); accept/layout/blink.kicad_pcb: `blink.kicad_pcb` (Edge.Cuts 20 mm x 10 mm).

```toml
# case: conformance/cuprite/C53604_mech_layout_mismatch__mounting_hole/
schema = 1
code = "C53604"
slug = "mech_layout_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["mech.mounting_holes.mh1", "[5mm, 5mm]", "[5.2mm, 5mm]"]
witness = { field = "mounting_holes", name = "mh1" }
[accept]
allow = []
```

Both boards are the `C53603` accept board plus `    part mh1: lib.generic.mounting_hole_m3;` and, in `mech { }`, `mounting_holes: { mh1: { pos: [5mm, 5mm] +/- 0.1mm source "case fixture", d: 3.2mm, plated: true } }`; the layout line carries `origin: [100mm, 100mm]`. The accept layout places the footprint of `mh1` at KiCad (105, 95); the refuse layout at (105.2, 95).

```toml
# case: conformance/cuprite/C53604_mech_layout_mismatch__no_part/
schema = 1
code = "C53604"
slug = "mech_layout_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["mech.mounting_holes.mh9", "no_part"]
witness = { field = "mounting_holes", name = "mh9" }
[accept]
allow = []
```

The refuse board names `mh9` in `mounting_holes` and declares only the part `mh1`.

```toml
# case: conformance/cuprite/C53604_mech_layout_mismatch__thermal_pad/
schema = 1
code = "C53604"
slug = "mech_layout_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["mech.thermal_pads.u1", "[9.6mm, 2mm]", "[9.8mm, 2mm]"]
witness = { field = "thermal_pads", name = "u1" }
[accept]
allow = []
```

Both boards are the `C53603` accept board plus `use lib.fx.fx_ep;`, `    part u1: fx_ep;`, `u1.vdd` on the rail `v5`, `u1.gnd` and `u1.ep` on `gnd`, `power_mode run;`, a supply of `3.2Vdc..=3.4Vdc`, and, in `mech { }`, `thermal_pads: { u1: { area: 5[mm^2], side: .mount_face, k_z: 10[W/(m*K)]..=15[W/(m*K)] source "case fixture", pose: [9.6mm, 2mm] } }`; the layout line carries `origin: [100mm, 100mm]`. The footprint of `u1` has pad `9` (the pin `ep`, kind `exposed_pad`) as a copper 2 x 2 mm pad at (-1, 0), a copper 1 x 1 mm pad at (2, 0) and an aperture on `F.Paste` only at (5, 5), which is not counted: the centroid is 0.4 mm left of the footprint origin. The accept layout places the footprint at KiCad (110, 98), so the centroid reads [9.6mm, 2mm]; the refuse layout at (110.2, 98).

```toml
# case: conformance/cuprite/C53604_mech_layout_mismatch__thermal_pad_rotated/
schema = 1
code = "C53604"
slug = "mech_layout_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["mech.thermal_pads.u1", "[10mm, 1.6mm]", "[9.6mm, 2mm]"]
witness = { field = "thermal_pads", name = "u1" }
[accept]
allow = []
```

The boards are those of `C53604_mech_layout_mismatch__thermal_pad` with `pose: [10mm, 1.6mm]`. The accept layout turns the footprint of `u1` by 90 degrees (`(at 110 98 90)`, the pads of that footprint keep their local places, each pad `at` carrying the angle), which moves the centroid to 0.4 mm below the footprint origin on the screen; the refuse layout leaves the footprint at angle 0.

### C53605 layout_format_unsupported (cuprite)

Rule: KiCad file versions (7.20): a `.kicad_pcb` whose `(version N)` is not a row of the version table is refused, never read on a guess; not waivable.

```toml
# case: conformance/cuprite/C53605_layout_format_unsupported/
schema = 1
code = "C53605"
slug = "layout_format_unsupported"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:1:1"
message_contains = ["20261031", "covered"]
witness = { version = "20261031" }
[accept]
allow = []
```

refuse/: the `C53603 layout_netlist_mismatch` accept workspace with refuse/layout/blink.kicad_pcb = `conformance/cuprite/_fixtures/kicad/unsupported/blink_v20261031.kicad_pcb` (a KiCad development-build file, header `(version 20261031)`); accept/: the `C53603 layout_netlist_mismatch` accept workspace unchanged (file version 20260206, KiCad 10.0).

### C53701 current_sampled_early (quartzite)

Rule: The K2 window row is refuted when the commit owner's carrier does not match the board's `drive(f_pwm, align)` (note `carrier_mismatch`) or the duty clamp exceeds `duty_max_allowed`.

```toml
# case: conformance/quartzite/C53701_current_sampled_early__cuprite/
schema = 1
code = "C53701"
slug = "current_sampled_early"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:2:55"
message_contains = ["carrier_mismatch", "center", "edge"]
witness = { note = "carrier_mismatch" }
[accept]
allow = ["C53722", "C53724", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .edge, repeat: 1, break: .outputs_disabled);
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
```

### C53702 regen_latency (quartzite)

Rule: The H14 `progress` claim must carry the row's `within` and `when` (K7 semantic hash); a mismatch is `refuted(bound_mismatch)`.

```toml
# case: conformance/quartzite/C53702_regen_latency__cuprite/
schema = 1
code = "C53702"
slug = "regen_latency"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:2:38"
message_contains = ["vbus_clamp", "bound_mismatch", "50us"]
witness = { row = "cuprite:t.progress.vbus_clamp", got = "1ms", bound = "50us" }
[accept]
allow = ["C53722", "C53723", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require progress vbus_clamp: on v_bus within 50us when v_bus > 30V proved_by quartzite:t.regen;
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
progress vbus_clamp: on v_bus within 1ms when v_bus > 30V;
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require progress vbus_clamp: on v_bus within 50us when v_bus > 30V proved_by quartzite:t.regen;
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
progress vbus_clamp: on v_bus within 50us when v_bus > 30V;
```

### C53703 dead_time_short (quartzite)

Rule: The solved controller dead time plus the driver's must cover the FET corner sum in the K6b row.

```toml
# case: conformance/quartzite/C53703_dead_time_short__cuprite/
schema = 1
code = "C53703"
slug = "dead_time_short"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:3:74"
message_contains = ["cuprite:t.dead_time", "t_dead_ctl"]
witness = { row = "cuprite:t.dead_time" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require dead_time: margin >= 20ns source "gate-loop ringing";
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net pwm_ah: push_pull { mcu.pa8 as tim1.ch1, drv.inha }
    net pwm_al: push_pull { mcu.pb13 as tim1.ch1n, drv.inla }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 20ns..=30ns);
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require dead_time: margin >= 20ns source "gate-loop ringing";
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net pwm_ah: push_pull { mcu.pa8 as tim1.ch1, drv.inha }
    net pwm_al: push_pull { mcu.pb13 as tim1.ch1n, drv.inla }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns);
```

### C53704 part_name_ambiguous (cuprite)

Rule: A part identity must resolve exactly one variant; facet tables are keyed by identity.

```toml
# case: conformance/cuprite/C53704_part_name_ambiguous/
schema = 1
code = "C53704"
slug = "part_name_ambiguous"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:15"
message_contains = ["drv8323", "drv8323rs", "drv8323rh"]
witness = { part = "drv", candidates = ["drv8323rs", "drv8323rh", "drv8323s", "drv8323h"] }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53705 csa_linear_range (cuprite)

Rule: H2: ripple plus peak current must stay inside the CSA linear range.

```toml
# case: conformance/cuprite/C53705_csa_linear_range/
schema = 1
code = "C53705"
slug = "csa_linear_range"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:86"
message_contains = ["i_a", "linear range", "gain"]
witness = { chain = "i_a", gain = "40" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 40); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

### C53706 sense_fact_restated (quartzite)

Rule: A quartzite `sensor` receives `map`, `rails` and `noise` from the chain; authoring one is a restatement.

```toml
# case: conformance/quartzite/C53706_sense_fact_restated__cuprite/
schema = 1
code = "C53706"
slug = "sense_fact_restated"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:2:50"
message_contains = ["map", "board.i_a"]
witness = { field = "map", chain = "board.i_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let ia = board.adc1.ch(1).sense(from: board.i_a, map: 0.0122[A/count]);
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let ia = board.adc1.ch(1).sense(from: board.i_a);
```

### C53707 current_range_short (cuprite)

Rule: H3: the chain's range must cover the current including overshoot.

```toml
# case: conformance/cuprite/C53707_current_range_short/
schema = 1
code = "C53707"
slug = "current_range_short"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:39"
message_contains = ["i_a", "range"]
witness = { chain = "i_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 20mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

### C53708 converter_source_weak (cuprite)

Rule: H4: the sample time must cover `max(10, (bits + 2) * ln 2)` source time constants (AN2834 s4.2.8; ten at 12 bits).

```toml
# case: conformance/cuprite/C53708_converter_source_weak/
schema = 1
code = "C53708"
slug = "converter_source_weak"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:112"
message_contains = ["i_a", "t_sample", "source impedance"]
witness = { chain = "i_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage filter = rc(r: 10kohm, c: 1nF); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage filter = rc(r: 100ohm, c: 1nF); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

### C53709 sense_chain_mode_invalid (quartzite)

Rule: A chain is read only in its `in_modes`.

```toml
# case: conformance/quartzite/C53709_sense_chain_mode_invalid/
schema = 1
code = "C53709"
slug = "sense_chain_mode_invalid"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:6:43"
message_contains = ["i_a", "coast", "in_modes"]
witness = { chain = "board.i_a", mode = "coast" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
use cuprite:t@a.power_modes as pm;
event stop;
let adc1 = board.adc1.claim(continuous, min_sample_time: 0.5us);
let ia = adc1.ch(1).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);
task idle_log(ia: Sensor<auto>) { let x = ia.read() catch return; }
run idle_log(ia) every 1ms budget 20us;
mode run_d entry case pm.drive { on .stop -> idle_m; }
mode idle_m case pm.coast { }
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a.board_netlist as board;
use cuprite:t@a.power_modes as pm;
event stop;
let adc1 = board.adc1.claim(continuous, min_sample_time: 0.5us);
let ia = adc1.ch(1).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);
task idle_log(ia: Sensor<auto>) { let x = ia.read() catch return; }
run idle_log(ia) every 1ms budget 20us;
mode run_d entry case pm.drive { on .stop -> idle_m; }
mode idle_m case pm.coast { stops [idle_log]; }
```

### C53710 driver_setting_restated (quartzite)

Rule: A cuprite literal for a register-sourced driver setting restates the register writer's value.

```toml
# case: conformance/quartzite/C53710_driver_setting_restated/
schema = 1
code = "C53710"
slug = "driver_setting_restated"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/board.cup:12:86"
message_contains = ["drv.csa_ctrl.gain", "register"]
witness = { setting = "gain", part = "drv" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", gain = 20 }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", gain = 20 }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 40); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

### C53711 pwm_mode_runtime_change (cuprite)

Rule: `pwm_mode` is a design constant in v0; a reachable set of more than one mode (the register's reset value counts, 7.3) is refused; the span is the part's declaration.

```toml
# case: conformance/cuprite/C53711_pwm_mode_runtime_change/
schema = 1
code = "C53711"
slug = "pwm_mode_runtime_change"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:10"
message_contains = ["pwm_mode", "6x", "3x"]
witness = { part = "drv" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x", ".pwm3x"] }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x"] }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53712 pwm_mode_unsupported (cuprite)

Rule: 1x PWM mode is refused in v0 (the commutation table lives in the part); the mode is the writer's `RegisterSet@1` value, the span the part's declaration.

```toml
# case: conformance/cuprite/C53712_pwm_mode_unsupported/
schema = 1
code = "C53712"
slug = "pwm_mode_unsupported"
emitter = "cuprite"
stage = 5
also_allow = ["C53711"]
[[refuse]]
at = "src/board.cup:6:10"
message_contains = ["pwm_mode", "1x"]
witness = { part = "drv", mode = "1x" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x", ".pwm1x"] }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", pwm_mode = [".pwm6x"] }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53713 cal_crosstalk (cuprite)

Rule: No chain of a driver is read while any channel of that driver calibrates.

```toml
# case: conformance/cuprite/C53713_cal_crosstalk/
schema = 1
code = "C53713"
slug = "cal_crosstalk"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:166"
message_contains = ["i_a", "i_b", "drive"]
witness = { read = "i_a", calibrating = "i_b" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
    sense_chain i_b: Current { stage shunt = rs[1]; stage amp = drv.csa(ch: b, gain: 20); stage adc = mcu.adc1.ch(2); in_modes [drive, brake]; cal: { driver: { at: [drive.entry], hold: 100us } }; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
    sense_chain i_b: Current { stage shunt = rs[1]; stage amp = drv.csa(ch: b, gain: 20); stage adc = mcu.adc1.ch(2); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: coast, when: omega_m <= 5[rad/s] } }; }
}
```

### C53714 cal_while_switching (cuprite)

Rule: The driver calibration step runs only in a mode whose bridge is off.

```toml
# case: conformance/cuprite/C53714_cal_while_switching/
schema = 1
code = "C53714"
slug = "cal_while_switching"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:240"
message_contains = ["i_a", "drive", "bridge"]
witness = { chain = "i_a", mode = "drive" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: drive, when: omega_m <= 5[rad/s] } }; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; cal: { driver: { at: [boot, fault_safe.entry], hold: 100us }, zero_current: { window: 64, mode: coast, when: omega_m <= 5[rad/s] } }; }
}
```

### C53715 unidirectional_on_bidirectional_current (cuprite)

Rule: A bidirectional current needs the bidirectional bias.

```toml
# case: conformance/cuprite/C53715_unidirectional_on_bidirectional_current/
schema = 1
code = "C53715"
slug = "unidirectional_on_bidirectional_current"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:96"
message_contains = ["i_a", "bidirectional"]
witness = { chain = "i_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20, bias: vref_minus(0.3V)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20, bias: vref_half); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; }
}
```

### C53716 nfault_storm_unhandled (cuprite)

Rule: A fault in a retry mode needs storm handling on the nFAULT edge input.

```toml
# case: conformance/cuprite/C53716_nfault_storm_unhandled/
schema = 1
code = "C53716"
slug = "nfault_storm_unhandled"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["nfault", "retry", "storm"]
witness = { net = "nfault", fault = "VDS_OCP" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "retry", t_retry = "50us" }
edge_input_pa3 = { storm = "none" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "retry", t_retry = "50us" }
edge_input_pa3 = { storm = "mask_for(10ms)" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
}
```

### C53717 fault_recovery_missing (cuprite)

Rule: A latched fault needs a declared recovery.

```toml
# case: conformance/cuprite/C53717_fault_recovery_missing/
schema = 1
code = "C53717"
slug = "fault_recovery_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["drv", "latched", "recovery"]
witness = { part = "drv", fault = "VDS_OCP" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "latched" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "latched" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: .spi_clear) source "CLR_FLT write by task current";
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
}
```

### C53718 report_only_unbudgeted (cuprite)

Rule: A report-only fault moves protection to firmware and needs a budgeted `progress` row.

```toml
# case: conformance/cuprite/C53718_report_only_unbudgeted/
schema = 1
code = "C53718"
slug = "report_only_unbudgeted"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["report", "t_sc_withstand"]
witness = { part = "drv" }
[accept]
allow = ["C53722", "C53723", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "report_only" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "report_only" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }
    require progress ocp_fw: on fault within 2us when drv.fault proved_by quartzite:t.current;
}
```

### C53719 vds_reference_mismatch (cuprite)

Rule: The low-side VDS reference of the chosen setting must match the board netting.

```toml
# case: conformance/cuprite/C53719_vds_reference_mismatch/
schema = 1
code = "C53719"
slug = "vds_reference_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["sn_a", "VDS"]
witness = { net = "sn_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ls_ref = "sh" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ls_ref = "sn" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net sn_a: analog { drv.sn_a, rs[0].p2 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net sn_a: analog { drv.sn_a, rs[0].p2 }
}
```

### C53720 driver_bringup_sequence (quartzite)

Rule: ENABLE goes high only after the supply is shown above UVLO rise, then `t_wake`, configuration with read-back, calibration, `drive`. The program claims no timer, so its generated panic path lowers ENABLE with no input shown low (`C53721 sleep_with_inputs_high`, allowed in both runs).

```toml
# case: conformance/quartzite/C53720_driver_bringup_sequence/
schema = 1
code = "C53720"
slug = "driver_bringup_sequence"
emitter = "quartzite"
stage = 5
also_allow = ["C53721"]
[[refuse]]
at = "src/t.qz:3:8"
message_contains = ["drv_en", "UVLO", "t_wake"]
witness = { step = "enable_before_uvlo" }
[accept]
allow = ["C53721", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net drv_en: push_pull { mcu.pb0 as gpio.out, drv.enable_in }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let en = board.drv_en;
init { en.set(true); }
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net drv_en: push_pull { mcu.pb0 as gpio.out, drv.enable_in }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let en = board.drv_en;
init { await board.v_bus.read() > 6V; en.set(true); wait drv.t_wake.hi; drv.configure(readback: all); }
```

### C53721 sleep_with_inputs_high (quartzite)

Rule: A sleep entry (an ENABLE low not shown to end within `t_rst.hi`) lowers ENABLE only once every high-side input is low; one is low from the commit event of a write, to the channel whose timer pin drives it, that holds it inactive for the whole period (`0%` where that pin is `out:`, `100%` where it is `out_n:`, at an end the timer profile holds), or, on the generated panic path, one made low by a `.outputs_disabled` break write of that timer that the path makes before ENABLE's safe state (the break latency and the input's fall on its pull are not counted).

```toml
# case: conformance/quartzite/C53721_sleep_with_inputs_high/
schema = 1
code = "C53721"
slug = "sleep_with_inputs_high"
emitter = "quartzite"
stage = 5
also_allow = ["C53720"]
[[refuse]]
at = "src/t.qz:3:56"
message_contains = ["drv_en", "INx"]
witness = { step = "enable_low_with_inputs_high" }
[accept]
allow = ["C53720", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net drv_en: push_pull { mcu.pb0 as gpio.out, drv.enable_in }
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net g_bh: push_pull { drv.ghb, q[2].g }
    net g_bl: push_pull { drv.glb, q[3].g }
    net g_ch: push_pull { drv.ghc, q[4].g }
    net g_cl: push_pull { drv.glc, q[5].g }
    net pwm_ah: push_pull { mcu.pa8 as tim1.ch1, drv.inha }
    net pwm_al: push_pull { mcu.pb13 as tim1.ch1n, drv.inla }
    net pwm_bh: push_pull { mcu.pa9 as tim1.ch2, drv.inhb }
    net pwm_bl: push_pull { mcu.pb14 as tim1.ch2n, drv.inlb }
    net pwm_ch: push_pull { mcu.pa10 as tim1.ch3, drv.inhc }
    net pwm_cl: push_pull { mcu.pb15 as tim1.ch3n, drv.inlc }
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let en = board.drv_en;
task brake_bridge(en: Pin[Output], pwm: Saturating<Pwm3>) { en.set(false); pwm.duty([0%, 0%, 0%]) commit at tim1.update; }
run brake_bridge(en, pwm) every 10ms budget 20us;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns, duty: 50%);
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns, duty: 50%);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns, duty: 50%);
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net drv_en: push_pull { mcu.pb0 as gpio.out, drv.enable_in }
    net g_ah: push_pull { drv.gha, q[0].g }
    net g_al: push_pull { drv.gla, q[1].g }
    net g_bh: push_pull { drv.ghb, q[2].g }
    net g_bl: push_pull { drv.glb, q[3].g }
    net g_ch: push_pull { drv.ghc, q[4].g }
    net g_cl: push_pull { drv.glc, q[5].g }
    net pwm_ah: push_pull { mcu.pa8 as tim1.ch1, drv.inha }
    net pwm_al: push_pull { mcu.pb13 as tim1.ch1n, drv.inla }
    net pwm_bh: push_pull { mcu.pa9 as tim1.ch2, drv.inhb }
    net pwm_bl: push_pull { mcu.pb14 as tim1.ch2n, drv.inlb }
    net pwm_ch: push_pull { mcu.pa10 as tim1.ch3, drv.inhc }
    net pwm_cl: push_pull { mcu.pb15 as tim1.ch3n, drv.inlc }
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let en = board.drv_en;
task brake_bridge(pwm: Saturating<Pwm3>) { pwm.duty([0%, 0%, 0%]) commit at tim1.update; }
run brake_bridge(pwm) every 10ms budget 20us;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
let ph_a = tim1.ch(1).pwm(out: board.g_ah, out_n: board.g_al, dead_time: 95ns..=105ns, duty: 50%);
let ph_b = tim1.ch(2).pwm(out: board.g_bh, out_n: board.g_bl, dead_time: 95ns..=105ns, duty: 50%);
let ph_c = tim1.ch(3).pwm(out: board.g_ch, out_n: board.g_cl, dead_time: 95ns..=105ns, duty: 50%);
let pwm = std.pwm3(ph_a, ph_b, ph_c, max: 88%);
```

### C53722 dead_time_unproved (cuprite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/cuprite/C53722_dead_time_unproved/
schema = 1
code = "C53722"
slug = "dead_time_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["cuprite:t.dead_time"]
witness = { row = "cuprite:t.dead_time" }
[accept]
allow = ["C53808"]
```

refuse/carries/carries.toml:
```toml
proofs = []
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "quartzite:t.current.proof.dead_time.dead_time", proves = "cuprite:t.dead_time", outcome = "proved" }]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require dead_time: margin >= 20ns source "ringing";
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require dead_time: margin >= 20ns source "ringing";
}
```

### C53723 regen_latency_unproved (cuprite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/cuprite/C53723_regen_latency_unproved/
schema = 1
code = "C53723"
slug = "regen_latency_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["cuprite:t.progress.vbus_clamp"]
witness = { row = "cuprite:t.progress.vbus_clamp" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
proofs = []
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "quartzite:t.regen.proof.regen_latency.progress.vbus_clamp", proves = "cuprite:t.progress.vbus_clamp", outcome = "proved" }]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require progress vbus_clamp: on v_bus within 50us when v_bus > 30V proved_by quartzite:t.regen;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require progress vbus_clamp: on v_bus within 50us when v_bus > 30V proved_by quartzite:t.regen;
}
```

### C53724 settle_window_unproved (cuprite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/cuprite/C53724_settle_window_unproved/
schema = 1
code = "C53724"
slug = "settle_window_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/board.cup:14:5"
message_contains = ["cuprite:t.duty_max.i_a"]
witness = { row = "cuprite:t.duty_max.i_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
proofs = []
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "quartzite:t.current.proof.settle_window.duty_max.i_a", proves = "cuprite:t.duty_max.i_a", outcome = "proved" }]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

### C53725 settle_window_no_trigger (cuprite)

Rule: A `duty_max` row needs a chain whose ADC is triggered by its bridge timer and whose primary plant composes a `bridge`.

```toml
# case: conformance/cuprite/C53725_settle_window_no_trigger/
schema = 1
code = "C53725"
slug = "settle_window_no_trigger"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:14:5"
message_contains = ["i_a", "bridge"]
witness = { chain = "i_a" }
[accept]
allow = ["C53722", "C53724", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: 20); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    sense_chain i_a: Current { stage shunt = rs[0]; stage amp = drv.csa(ch: a, gain: register(drv.csa_ctrl.gain, reset: 20)); stage adc = mcu.adc1.ch(1); in_modes [drive, brake]; plant p; }
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv; sense = [i_a] } valid: { v_bus: 9V..=30V } }
    require duty_max i_a: <= board.i_a.duty_max_allowed proved_by quartzite:t.current;
}
```

### C53726 switching_facts_missing (cuprite)

Rule: Bridges and the dead-time row (7.3, decision N14-C8): a reachable drive strength with no FET switching band uses the gate-charge bound `qg.hi / i_sink.lo`; a FET facet with neither a band nor `qg` is refused, and no `dead_time` row is derived. The fixture facet `fet_40v_onepoint` (`lib.example`) carries one switching band and no `qg`.

```toml
# case: conformance/cuprite/C53726_switching_facts_missing/
schema = 1
code = "C53726"
slug = "switching_facts_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:7:16"
message_contains = ["fet_40v_onepoint", "qg"]
witness = { part = "q", polarity = "idrive_n", strength = "60mA", corner = "hot" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_onepoint;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53727 recovery_pulse_out_of_band (cuprite)

Rule: Gate-driver facts (7.3, Faults): an `enable_pulse` recovery low time lies inside the facet `t_rst` band, `8us..=40us` on `drv8323rs`; a longer low time is a sleep entry.

```toml
# case: conformance/cuprite/C53727_recovery_pulse_out_of_band/
schema = 1
code = "C53727"
slug = "recovery_pulse_out_of_band"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:119"
message_contains = ["drv", "t_rst", "8us..=40us"]
witness = { part = "drv", t = "50us", band = "8us..=40us" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "latched" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", ocp_mode = "latched" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: enable_pulse(50us)) source "ENABLE low pulse by task current";
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]], recovery: enable_pulse(20us)) source "ENABLE low pulse by task current";
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53728 chopper_sink_short (cuprite)

Rule: H14 (7.5): once on, the chopper sinks more than the regeneration current at the lowest true trip voltage, `v_trip_lo / r.hi > i_regen.hi`.

```toml
# case: conformance/cuprite/C53728_chopper_sink_short/
schema = 1
code = "C53728"
slug = "chopper_sink_short"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/esc_a.cup:1:1"
message_contains = ["brake_a", "6.1", "10"]
witness = { part = "brake_a" }
[accept]
allow = []
```

refuse/: the `esc_a` fixture workspace (`conformance/cuprite/_fixtures/esc_a/`) with `part r_brake: lib.example.res_4r7_50w;` (4.7 ohm +/- 5%: 30.06 V / 4.935 ohm = 6.1 A, below `i_regen.hi` 10 A); accept/: the fixture unchanged (13.0 A).

### C53729 regen_trip_in_supply_band (cuprite)

Rule: H14 (7.5): the lowest true trip voltage `v_ov_trip - 2 * (gain_err.hi * v_ov_trip + offset.hi)` (the lowest true bus at which the guard `v.hi > v_ov_trip` can fire) lies above `v_oc.hi` of every power-input port that feeds the bus.

```toml
# case: conformance/cuprite/C53729_regen_trip_in_supply_band/
schema = 1
code = "C53729"
slug = "regen_trip_in_supply_band"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/esc_a.cup:1:1"
message_contains = ["vbus_clamp", "29.87", "30"]
witness = { claim = "vbus_clamp", port = "vin" }
[accept]
allow = []
```

refuse/: the `esc_a` fixture workspace with `when v_bus > 31V` in the `progress vbus_clamp` row (the value decision N14-C25 replaced); accept/: the fixture unchanged (`when v_bus > 31.2V`, `v_trip_lo` 30.06 V).

### C53730 regen_bus_overvoltage (cuprite)

Rule: H14 (7.5): the bus-bound row, `v_bus.max = v_ov_trip + i_regen.hi * (d_det + d_act) / C_bus.lo` at or below the smallest `abs_max` voltage of any part on the bus rail; a hard-limit inline row, so the refutation takes no waiver and stands whether or not the `progress` row is proved.

```toml
# case: conformance/cuprite/C53730_regen_bus_overvoltage/
schema = 1
code = "C53730"
slug = "regen_bus_overvoltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/esc_a.cup:1:1"
message_contains = ["vbus_clamp", "35.94", "c_bus"]
witness = { claim = "vbus_clamp", part = "c_bus" }
[accept]
allow = []
```

refuse/: the `esc_a` fixture workspace (`conformance/cuprite/_fixtures/esc_a/`) with `part c_bus: fx_cap_330u_35v;` (330 uF +/- 20%: `C_bus.lo` 264 uF, 31.2 V + 10 A x 125.1 us / 264 uF = 35.94 V, above the 35 V `abs_max` of `c_bus`); accept/: the fixture unchanged (376 uF, 34.53 V).

### C53801 ocp_window (cuprite)

Rule: H11 (7.5), first clause: `rds_on(T.max) * i_max < v_ds_trip.lo`, so the VDS OCP does not trip in normal operation; a 0.06V trip setting is reached by the FET's hot drop at full current.

```toml
# case: conformance/cuprite/C53801_ocp_window/
schema = 1
code = "C53801"
slug = "ocp_window"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:10"
message_contains = ["br", "rds_on", "v_ds_trip"]
witness = { bridge = "br" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.06V" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.45V" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53802 edge_input_unfiltered (cuprite)

Rule: (v0.5) An edge input's filter time constant must match the signal bandwidth.

```toml
# case: conformance/cuprite/C53802_edge_input_unfiltered/
schema = 1
code = "C53802"
slug = "edge_input_unfiltered"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["enc_a"]
witness = { net = "enc_a" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```
accept/lithos.toml:
```toml
edition = "0.1"
[cuprite]
version = "0.5"
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net enc_a: analog { enc.a, mcu.pa0 }  // no filter, 2MHz signal
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    net enc_a: analog { enc.a, r_f.p1 }
    net enc_a_f: analog { r_f.p2, c_f.p1, mcu.pa0 }
}
```

### C53803 clamp_sizing (cuprite)

Rule: A TVS clamp must carry the event's peak pulse current. The fixture clamps `fx_tvs_small` and `fx_tvs_ld` state `ratings.i_pp` with a `t_pulse` above the `load_dump_5b` duration; E6 reads the same row at the event, so the refuse run also prints `C50601 current_rating` on `tvs`.

```toml
# case: conformance/cuprite/C53803_clamp_sizing/
schema = 1
code = "C53803"
slug = "clamp_sizing"
emitter = "cuprite"
stage = 5
also_allow = ["C50601"]
[[refuse]]
at = "src/board.cup:13:15"
message_contains = ["tvs", "load_dump_5b"]
witness = { event = "load_dump_5b", part = "tvs" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "events listed in supply_event"), supply_event from std.tables.dc24@snoaa13 [load_dump_5b] }
    part tvs: fx_tvs_small;
    ref gnd: ground { vin.gnd, tvs.a }
    rail vin_raw from vin.vin { tvs.k }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { v_oc: 18Vdc..=30Vdc, i: 0A..=10A, transient: none(because: "events listed in supply_event"), supply_event from std.tables.dc24@snoaa13 [load_dump_5b] }
    part tvs: fx_tvs_ld;
    ref gnd: ground { vin.gnd, tvs.a }
    rail vin_raw from vin.vin { tvs.k }
}
```

### C53804 reverse_polarity (cuprite)

Rule: Every pin and body diode on the rail is checked at negative bus for `reverse` events.

```toml
# case: conformance/cuprite/C53804_reverse_polarity/
schema = 1
code = "C53804"
slug = "reverse_polarity"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["reverse", "vin"]
witness = { event = "reverse", port = "vin" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from std.tables.dc24@snoaa13 [reverse, load_dump_5b] }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from std.tables.dc24@snoaa13 [reverse, load_dump_5b] }
    part q_rev: fet_40v_2m5;  // reverse-blocking FET in the vin path
}
```

### C53805 uvlo_window (cuprite)

Rule: Every functional mode keeps the supply above the UVLO fall threshold through every supply event, and above the rise threshold after it (decision N14-C93) (the drive nets below UVLO fall are `C53815 brownout_drive_not_off`).

```toml
# case: conformance/cuprite/C53805_uvlo_window/
schema = 1
code = "C53805"
slug = "uvlo_window"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:75"
message_contains = ["pulse_4_crank", "uvlo"]
witness = { event = "pulse_4_crank" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from std.tables.auto12v@snoaa13 [pulse_4_crank] }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from std.tables.auto12v@snoaa13 [pulse_4_crank] }
    power_mode cranking;
}
```

### C53806 supply_event_unsourced (cuprite)

Rule: Every supply event row carries `source`.

```toml
# case: conformance/cuprite/C53806_supply_event_unsourced/
schema = 1
code = "C53806"
slug = "supply_event_unsourced"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["vin", "source"]
witness = { port = "vin" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from tables.fx_events [load_dump_58v_unsourced] }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { supply_event from tables.fx_events [load_dump_58v] }
}
```

### C53807 panic_path_slow (quartzite)

Rule: Same row, MCU-timer commit owner: a timer claimed without the outputs-disabled break state cannot meet the bound through the generated prologue.

```toml
# case: conformance/quartzite/C53807_panic_path_slow__cuprite/
schema = 1
code = "C53807"
slug = "panic_path_slow"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/t.qz:2:82"
message_contains = ["hard_fault", "break"]
witness = { row = "cuprite:t.hard_fault" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

refuse/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .idle_levels);
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/t.qz:
```quartzite
use cuprite:t@a as board;
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, repeat: 1, break: .outputs_disabled);
```

### C53808 panic_path_unproved (cuprite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/cuprite/C53808_panic_path_unproved/
schema = 1
code = "C53808"
slug = "panic_path_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/board.cup:11:5"
message_contains = ["cuprite:t.hard_fault"]
witness = { row = "cuprite:t.hard_fault" }
[accept]
allow = ["C53722"]
```

refuse/carries/carries.toml:
```toml
proofs = []
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "quartzite:t.current.proof.panic_path.hard_fault", proves = "cuprite:t.hard_fault", outcome = "proved" }]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53810 heartbeat_row_missing (cuprite)

Rule: When row 2 is due (RTL PWM and an MCU pin on the bridge module's heartbeat net) it must be authored.

```toml
# case: conformance/cuprite/C53810_heartbeat_row_missing/
schema = 1
code = "C53810"
slug = "heartbeat_row_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:16:5"
message_contains = ["hb", "heartbeat"]
witness = { net = "hb" }
[accept]
allow = ["C50101", "C50402", "C52601", "C51501", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
interface = { writer = "galena:foc", ports = { hb = { dir = "in", role = "heartbeat", io_standard = "LVCMOS33" } } }
```
accept/carries/carries.toml:
```toml
interface = { writer = "galena:foc", ports = { hb = { dir = "in", role = "heartbeat", io_standard = "LVCMOS33" } } }
```

refuse/src/board.cup:
```cuprite
use galena:foc.interface as fpga_if;

board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    part fpga: fx_fpga;
    part r_hb: generic.resistor { r: 10kohm +/- 1%, size: 0402 }
    ref gnd: ground { r_hb.p2 }
    net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }   // fpga_if.hb is the foc module's role heartbeat port; r_hb pulls it low
    require hard_fault: off(br) within 8ms source "SOA" proved_by galena:foc;
}
```

accept/src/board.cup:
```cuprite
use galena:foc.interface as fpga_if;

board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    part fpga: fx_fpga;
    part r_hb: generic.resistor { r: 10kohm +/- 1%, size: 0402 }
    ref gnd: ground { r_hb.p2 }
    net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }
    require hard_fault: off(br) within 8ms source "SOA" proved_by galena:foc;
    require heartbeat: beats(board.hb, interval: <= 2.1ms, hold_off: >= 20ms) source "two d_hb plus jitter" proved_by quartzite:t.watchdog;
}
```

### C53811 heartbeat_net_unbound (cuprite)

Rule: A row 2 must name a net bound both to an MCU pin and to a `role heartbeat` port of an RTL-PWM bridge module.

```toml
# case: conformance/cuprite/C53811_heartbeat_net_unbound/
schema = 1
code = "C53811"
slug = "heartbeat_net_unbound"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:18:5"
message_contains = ["hb", "heartbeat"]
witness = { net = "hb" }
[accept]
allow = ["C50101", "C50402", "C52601", "C51501", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
interface = { writer = "galena:foc", ports = { hb = { dir = "in", role = "heartbeat", io_standard = "LVCMOS33" } } }
```
accept/carries/carries.toml:
```toml
interface = { writer = "galena:foc", ports = { hb = { dir = "in", role = "heartbeat", io_standard = "LVCMOS33" } } }
```

refuse/src/board.cup:
```cuprite
use galena:foc.interface as fpga_if;

board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by galena:foc;
    part fpga: fx_fpga;
    part r_hb: generic.resistor { r: 10kohm +/- 1%, size: 0402 }
    ref gnd: ground { r_hb.p2 }
    net hb: push_pull { mcu.pb1 as gpio.out, fpga.b0_2, r_hb.p1 }
    require heartbeat: beats(board.hb, interval: <= 2.1ms, hold_off: >= 20ms) source "two d_hb plus jitter" proved_by quartzite:t.watchdog;
}
```

accept/src/board.cup:
```cuprite
use galena:foc.interface as fpga_if;

board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by galena:foc;
    part fpga: fx_fpga;
    part r_hb: generic.resistor { r: 10kohm +/- 1%, size: 0402 }
    ref gnd: ground { r_hb.p2 }
    net hb: push_pull { mcu.pb1 as gpio.out, fpga_if.hb, fpga.b0_1, r_hb.p1 }
    require heartbeat: beats(board.hb, interval: <= 2.1ms, hold_off: >= 20ms) source "two d_hb plus jitter" proved_by quartzite:t.watchdog;
}
```

### C53812 mixed_commit_owner_unsupported (cuprite)

Rule: v0: every bridge of a board has one K6a commit owner, and CU-B2 rows are not bridge-qualified.

```toml
# case: conformance/cuprite/C53812_mixed_commit_owner_unsupported/
schema = 1
code = "C53812"
slug = "mixed_commit_owner_unsupported"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:11:5"
message_contains = ["hard_fault", "br", "v0"]
witness = { board = "t" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault br: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53813 bridge_off_time_missing (cuprite)

Rule: A board that declares a bridge authors CU-B2 row 1; every derived `dead_time` row copies its `proved_by`.

```toml
# case: conformance/cuprite/C53813_bridge_off_time_missing/
schema = 1
code = "C53813"
slug = "bridge_off_time_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:5"
message_contains = ["br", "hard_fault"]
witness = { board = "t", bridge = "br" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53814 short_ended_late (cuprite)

Rule: H11 (7.5), second clause: the OCP trip plus its deglitch completes before `t_sc_withstand.lo` of the bridge FETs; a 1.88V trip setting lets a short run past the FET's withstand time.

```toml
# case: conformance/cuprite/C53814_short_ended_late/
schema = 1
code = "C53814"
slug = "short_ended_late"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:10"
message_contains = ["br", "t_sc_withstand"]
witness = { bridge = "br" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", vds_lvl = "1.88V" }
```
accept/carries/carries.toml:
```toml
regset_drv = { writer = "quartzite:t.current", vds_lvl = "0.45V" }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
}
```

### C53815 brownout_drive_not_off (cuprite)

Rule: Supply events (7.4): while `v <= uvlo.fall.lo` in an event, every bridge drive net is at its `off:` level (the safe-load state of 7.3); a gate-driver input held only by an MCU pin is not off when the MCU browns out.

```toml
# case: conformance/cuprite/C53815_brownout_drive_not_off/
schema = 1
code = "C53815"
slug = "brownout_drive_not_off"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:14:9"
message_contains = ["pulse_4_crank", "inha", "off"]
witness = { port = "vin", event = "pulse_4_crank", net = "inha" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { transient: none(because: "events listed in supply_event"), supply_event from std.tables.auto12v@snoaa13 [pulse_4_crank] }
    power_mode cranking;
    net inha: push_pull { mcu.pa8, drv.inha }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    port vin: Power.dc.in { transient: none(because: "events listed in supply_event"), supply_event from std.tables.auto12v@snoaa13 [pulse_4_crank] }
    power_mode cranking;
    part r_inha: generic.resistor { r: 10kohm +/- 5% ~ norm(3sigma), size: 0402 }
    net inha: push_pull { mcu.pa8, drv.inha, r_inha.p1 }
    ref gnd: ground { r_inha.p2 }
    testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53901 plant_restates_foreign (cuprite)

Rule: A plant composes foreign dynamics by name and restates none of their numbers.

```toml
# case: conformance/cuprite/C53901_plant_restates_foreign/
schema = 1
code = "C53901"
slug = "plant_restates_foreign"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:100"
message_contains = ["j_rotor", "hematite:arm.rotor.dynamics"]
witness = { field = "inertia" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    plant p: Plant<s> side plant { compose rotor = hematite:arm.rotor.dynamics#fit=2; electrical { j_rotor = 3.1e-5[kg*m^2]; } valid: { v_bus: 9V..=30V } }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    plant p: Plant<s> side plant { compose rotor = hematite:arm.rotor.dynamics#fit=2; valid: { v_bus: 9V..=30V } }
}
```

### C53903 plant_valid_missing (cuprite)

Rule: Every plant declares its `valid` box.

```toml
# case: conformance/cuprite/C53903_plant_valid_missing/
schema = 1
code = "C53903"
slug = "plant_valid_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:5"
message_contains = ["p", "valid"]
witness = { plant = "p" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv } }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    plant p: Plant<s> side plant { electrical { bridge = br(averaged); driver = drv } valid: { v_bus: 9V..=30V } }
}
```

### C53904 thermal_intent_refuted (fluorite)

Rule: fluorite refutes a `part_temp` row when the part's reference node exceeds `limit.hi` at a witness corner of some state (fluorite 3.1), and a `drive_limit` row when the pump's shaft power exceeds `limit.hi` there (fluorite 3.4).

```toml
# case: conformance/fluorite/C53904_thermal_intent_refuted/
schema = 1
code = "C53904"
slug = "thermal_intent_refuted"
emitter = "fluorite"
stage = 5
[[refuse]]
at = "src/cool.flu:5:9"
message_contains = ["cuprite:t.part_temp.q[0]", "drive"]
witness = { row = "cuprite:t.part_temp.q[0]", state = "drive" }
[accept]
allow = []
```

refuse/carries/carries.toml:
```toml
part_temp_q = { rows = ["q[0]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=60degC", ref = "pad" }
```
accept/carries/carries.toml:
```toml
part_temp_q = { rows = ["q[0]"], limit = "100degC", heat = { drive = "0W..=2.5W", brake = "0W..=2.5W", coast = "0W..=0.05W", fault_safe = "0W" }, ambient = "-20degC..=60degC", ref = "pad" }
```

refuse/src/cool.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
system cool_t {
    boundary { temp_amb: -20degC..=60degC source "spec", states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }] }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(0.05[W/K]..=0.06[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

accept/src/cool.flu:
```fluorite
use cuprite:t@a.part_temp as ta;
system cool_t {
    boundary { temp_amb: -20degC..=60degC source "spec", states: [drive: { case: ta.drive }, brake: { case: ta.brake }, coast: { case: ta.coast }, safe: { case: ta.fault_safe }] }
    demand keep_cool: Demand over boundary.states {
        cool: ta[q] at tab;
        sink: boundary.temp_amb;
    }
    thermal net refines keep_cool {
        node tab;
        ta[q] -> tab -> g(2.0[W/K]..=3.0[W/K] source "fixture") -> boundary.temp_amb;
    }
}
```

### C53905 thermal_intent_unproved (cuprite)

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

```toml
# case: conformance/cuprite/C53905_thermal_intent_unproved/
schema = 1
code = "C53905"
slug = "thermal_intent_unproved"
emitter = "kernel(ledger_join)"
stage = 5
[[refuse]]
at = "src/board.cup:13:5"
message_contains = ["cuprite:t.part_temp.drv"]
witness = { row = "cuprite:t.part_temp.drv" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808", "R26301"]
```

refuse/carries/carries.toml:
```toml
proofs = []
facet_drv8323rs = { thermal = { t_j_max = "150degC" }, dissipation = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" } }
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.part_temp.drv", proves = "cuprite:t.part_temp.drv", outcome = "proved" }]
facet_drv8323rs = { thermal = { t_j_max = "150degC" }, dissipation = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" } }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require phase_limit: i_phase(br) <= 30A source "case fixture" proved_by quartzite:t.current;
    require part_temp drv: <= 105degC ref .pad source "pad limit";
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require phase_limit: i_phase(br) <= 30A source "case fixture" proved_by quartzite:t.current;
    require part_temp drv: <= 105degC ref .pad source "pad limit";
}
```

### C53906 thermal_row_inputs_missing (cuprite)

Rule: A `part_temp` row needs a derivable heat for every power mode, and `ref .junction` needs the facet `thermal.theta_jp`.

```toml
# case: conformance/cuprite/C53906_thermal_row_inputs_missing/
schema = 1
code = "C53906"
slug = "thermal_row_inputs_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:43"
message_contains = ["drv", "theta_jp"]
witness = { part = "drv", missing = "thermal.theta_jp" }
[accept]
allow = ["C50101", "C50402", "C52601", "C53722", "C53808", "R26301"]
```

refuse/carries/carries.toml:
```toml
facet_drv8323rs = { thermal = { t_j_max = "150degC" }, dissipation = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" } }
```
accept/carries/carries.toml:
```toml
proofs = [{ id = "fluorite:cool_t.proof.thermal_intent.part_temp.drv", proves = "cuprite:t.part_temp.drv", outcome = "proved" }]
facet_drv8323rs = { thermal = { t_j_max = "150degC" }, dissipation = { drive = "0W..=0.6W", brake = "0W..=0.5W", coast = "0W..=0.1W", fault_safe = "0W..=0.1W" } }
```

refuse/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require phase_limit: i_phase(br) <= 30A source "case fixture" proved_by quartzite:t.current;
    require part_temp drv: <= 105degC ref .junction source "die limit";
}
```

accept/src/board.cup:
```cuprite
board t rev a {
    boundary { temp_amb: -20degC..=60degC source "case fixture" }
    derating: none;
    layout: none source "case fixture";
    part mcu: stm32g4;
    part drv: drv8323rs;
    part q[6]: fet_40v_2m5;
    part rs[3]: generic.resistor { r: 5mohm +/- 1%, size: 2512 }
    inst br = std.half_bridges(driver: drv, high: [q[0], q[2], q[4]], low: [q[1], q[3], q[5]]);
    power_mode drive(f_pwm: 20kHz, align: .center) brake coast fault_safe;
    require hard_fault: off(br) within 8ms source "SOA" proved_by quartzite:t.current;
    require phase_limit: i_phase(br) <= 30A source "case fixture" proved_by quartzite:t.current;
    require part_temp drv: <= 105degC ref .pad source "pad limit";
}
```

### Board-study cases (decisions N14-C60..C74)

Cases of the board-study designs; the fixture facets they add (`fx_usbc16`, `fx_hdr3`, `fx_sw2`, `fx_mcu_pu`, `fx_diode`, `fx_reg5`, `fx_avr`, `fx_sr`, `fx_sr_rst`, `fx_ldo_env`) are at the end of the fixture block above.

### C53115 port_pins_wrong (cuprite)

Rule: Port pin map (7.2, decision N14-C60): a role binds one position or a list of joined positions; a position a role binds is written by the role only; positions no role binds keep `<connector>.<position>`.

```toml
# case: conformance/cuprite/C53115_port_pins_wrong/
schema = 1
code = "C53115"
slug = "port_pins_wrong"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:29"
message_contains = ["usb", "position_bound", "j1.a4b9"]
witness = { port = "usb", what = "position_bound", position = "j1.a4b9" }
[accept]
allow = ["C50101", "C53101"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load5;
  connector j1: fx_usbc16 { side: .top }
  port usb: Usb.C.sink on j1 { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture"), pins { vbus: a4b9, gnd: a1b12, cc1: a5, cc2: b5 } }
  ref gnd: ground { usb.gnd, ld.gnd }
  rail vbus from usb.vbus { j1.a4b9, ld.vdd }
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part ld: fx_load5;
  connector j1: fx_usbc16 { side: .top }
  port usb: Usb.C.sink on j1 { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture"), pins { vbus: [a4b9, b4a9], gnd: [a1b12, b1a12, shell], cc1: a5, cc2: b5 } }
  ref gnd: ground { usb.gnd, ld.gnd }
  rail vbus from usb.vbus { ld.vdd }
  unused { j1.a6, j1.a7, j1.a8, j1.b6, j1.b7, j1.b8 }: nc;
  testpoint tp_vbus: Probe { net: vbus, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53103 proto_kind_mismatch, two DTE faces (cuprite)

Rule: Proto rule (7.6, decision N14-C61): a mate joins complementary faces of one kind; two `Uart.dte` faces do not mate (one side is `Uart.dce`).

```toml
# case: conformance/cuprite/C53103_proto_kind_mismatch__uart_face/
schema = 1
code = "C53103"
slug = "proto_kind_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["probe.uart", "main.uart", "Uart"]
witness = { a = "probe.uart", b = "main.uart" }
[accept]
allow = ["C50101"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }
  todo;
}
```

refuse/src/dbg.cup:
```cuprite
board dbg rev a {
    port uart: Uart.dte on fx_hdr3.plug(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:dbg@a as dbg;

system s rev a {
    board main: t;
    board probe: dbg;
    mate m1: probe.uart <-> main.uart;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port uart: Uart.dte on fx_hdr3.receptacle(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }
  todo;
}
```

accept/src/dbg.cup:
```cuprite
board dbg rev a {
    port uart: Uart.dce on fx_hdr3.plug(3) { transient: none(because: "bench supply, case fixture"), pins { txd: 1, rxd: 2, gnd: 3 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:dbg@a as dbg;

system s rev a {
    board main: t;
    board probe: dbg;
    mate m1: probe.uart <-> main.uart;
}
```

### C50303 net_type_mismatch, driver behind a series resistor (cuprite)

Rule: E3 net type (7.3, decision N14-C62): a net's type is that of its strongest driver found on the net or along a series path; a push-pull output behind a series resistor makes the far net `push_pull`.

```toml
# case: conformance/cuprite/C50303_net_type_mismatch__series_path/
schema = 1
code = "C50303"
slug = "net_type_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:7"
message_contains = ["rx_in", "open_drain", "push_pull"]
witness = { net = "rx_in", type = "open_drain" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_out;
  part c: fx_in;
  part r1: generic.resistor { r: 1kohm +/- 1%, size: 0402 } source "case fixture"
  net tx: push_pull { d.o, r1.p1 }
  net rx_in: open_drain { r1.p2, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_out;
  part c: fx_in;
  part r1: generic.resistor { r: 1kohm +/- 1%, size: 0402 } source "case fixture"
  net tx: push_pull { d.o, r1.p1 }
  net rx_in: push_pull { r1.p2, c.i }
}
```

### C50201 undriven_input, button open (cuprite)

Rule: E2 over the `switch` axis (7.4, decision N14-C63): every obligation holds with a two-terminal switch `open` and `closed`; a button to ground with no pull leaves its net undriven when open.

```toml
# case: conformance/cuprite/C50201_undriven_input__switch_open/
schema = 1
code = "C50201"
slug = "undriven_input"
emitter = "cuprite"
stage = 5
also_allow = ["C50302"]
[[refuse]]
at = "src/board.cup:13:7"
message_contains = ["btn", "sw1", "open"]
witness = { net = "btn", case = "switch.sw1.open" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_pu;
  part sw1: fx_sw2;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net btn: open_drain { u2.pa0 as gpio.in, sw1.p1 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_pu;
  part sw1: fx_sw2;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  part r_pu: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  rail v3v3 from j1.vin { u2.vdd, r_pu.p1 }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net btn: open_drain { u2.pa0 as gpio.in, sw1.p1, r_pu.p2 }
}
```

### C50302 pull_wrong, program-enabled pull (cuprite)

Rule: E3 pull paths (7.3 `af`, decision N14-C70): a pin bound `as gpio.in_pu` counts the facet's internal pull-up outside `firmware_absent`; bound `as gpio.in` the net has no pull path.

```toml
# case: conformance/cuprite/C50302_pull_wrong__program_pull/
schema = 1
code = "C50302"
slug = "pull_wrong"
emitter = "cuprite"
stage = 5
also_allow = ["C50201"]
[[refuse]]
at = "src/board.cup:13:7"
message_contains = ["btn", "pull path"]
witness = { net = "btn", n = "0" }
[accept]
allow = ["C50201"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_pu;
  part sw1: fx_sw2;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net btn: open_drain { u2.pa0 as gpio.in, sw1.p1 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_pu;
  part sw1: fx_sw2;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, sw1.p2 }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net btn: open_drain { u2.pa0 as gpio.in_pu, sw1.p1 }
}
```

### C50401 supply_back_fed, undeclared diode feed (cuprite)

Rule: E4 source count (7.5, decision N14-C64): a member diode cathode whose anode is on another rail is a source; a rail whose fed sources differ from its `from` list is refused.

```toml
# case: conformance/cuprite/C50401_supply_back_fed__undeclared_feed/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:18:8"
message_contains = ["v5", "d2.k"]
witness = { rail = "v5", n = "2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode;
  part d2: fx_diode;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  rail va from j1.vin { d1.a }
  rail vb from j2.vin { d2.a }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from d1.k { d2.k, u1.vdd }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode;
  part d2: fx_diode;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  rail va from j1.vin { d1.a }
  rail vb from j2.vin { d2.a }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from [d1.k, d2.k] { u1.vdd }
}
```

### C50401 supply_back_fed, OR entry not a diode (cuprite)

Rule: Diode-OR (7.3, decision N14-C65): a `from [..]` list without `arbitrated_by` names only diode cathodes whose anodes are on rails; any other entry is refused (note `or_entry_not_diode`).

```toml
# case: conformance/cuprite/C50401_supply_back_fed__or_entry_not_diode/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:19:8"
message_contains = ["v5", "or_entry_not_diode", "u2.out"]
witness = { rail = "v5", note = "or_entry_not_diode" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode;
  part d2: fx_diode;
  part u2: fx_reg5;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd, u2.gnd }
  rail va from j1.vin { d1.a }
  rail vb from j2.vin { u2.in }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from [u2.out, d1.k] { u1.vdd }
  unused { d2.a, d2.k }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode;
  part d2: fx_diode;
  part u2: fx_reg5;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd, u2.gnd }
  rail va from j1.vin { d1.a }
  rail vb from j2.vin { u2.in }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5r from u2.out { d2.a }
  testpoint tp_5r: Probe { net: v5r, class: .pogo, side: .bottom }
  rail v5 from [d2.k, d1.k] { u1.vdd }
}
```

### C50401 supply_back_fed, port role list (cuprite) (cuprite)

Rule: Diode-OR (7.3, decision N14-C177): a `from [..]` list without `arbitrated_by` names only diode cathodes whose anodes are on rails; a list of port roles is refused (note `or_entry_not_diode`), because two supplies tied with no diode backfeed one another.

```toml
# case: conformance/cuprite/C50401_supply_back_fed__port_role_list/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:12:8"
message_contains = ["v5", "or_entry_not_diode", "j1.vin"]
witness = { rail = "v5", note = "or_entry_not_diode" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from [j1.vin, j2.vin] { u1.vdd }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode_cc;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  rail va from j1.vin { d1.a1 }
  rail vb from j2.vin { d1.a2 }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from [d1.k] { u1.vdd }
}
```

### C53117 boot_incomplete (cuprite)

Rule: `boot` fields (7.3, decision N14-C66): `mode`, `debug` and `reset` are all required; a part with no boot pin and no boot option word writes `mode: fixed -> .flash`, and an AVR programs over `.isp`.

```toml
# case: conformance/cuprite/C53117_boot_incomplete/
schema = 1
code = "C53117"
slug = "boot_incomplete"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:18:3"
message_contains = ["boot", "field_missing", "mode"]
witness = { what = "field_missing", field = "mode" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_avr;
  part c: fx_rx;
  part d: fx_out;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u3.gnd, c.gnd }
  rail v5 from j1.vin { u3.vcc }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net nrst: open_drain { u3.pb3 }
  net rx: push_pull { u3.pa5 as usart1.rx, d.o }
  net tx: push_pull { u3.pa6 as usart1.tx, c.i }
  unused { u3.pa4 }: nc;
  boot u3 { reset: u3.pb3 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_avr;
  part c: fx_rx;
  part d: fx_out;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u3.gnd, c.gnd }
  rail v5 from j1.vin { u3.vcc }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net nrst: open_drain { u3.pb3 }
  net rx: push_pull { u3.pa5 as usart1.rx, d.o }
  net tx: push_pull { u3.pa6 as usart1.tx, c.i }
  unused { u3.pa4 }: nc;
  boot u3 { mode: fixed -> .flash, debug: isp, reset: u3.pb3 }
}
```

### C53102 address_pin_open, address pin on a driven net (cuprite)

Rule: Address straps (7.6, decision N14-C67): an address pin is held by a `strap` net or by membership of a rail or ground; one on a net an output drives has no derived address.

```toml
# case: conformance/cuprite/C53102_address_pin_open__driven_pin/
schema = 1
code = "C53102"
slug = "address_pin_open"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u3", "a0"]
witness = { part = "u3", pin = "u3.a0" }
[accept]
allow = ["C50101"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_i2c_t2;
  part d: fx_out;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  unused { u3.sda, u3.scl }: nc;
  ref gnd: ground { j1.gnd }
  net a0: push_pull { d.o, u3.a0 }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u3: fx_i2c_t2;
  part d: fx_out;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  unused { u3.sda, u3.scl }: nc;
  ref gnd: ground { j1.gnd, u3.a0 }
  unused { d.o }: nc;
}
```

### C51401 tolerance_missing, dielectric outside the enum (cuprite)

Rule: E14 and the generic class table (7.3, decision N14-C68): `dielectric` is one of a closed enum; `1812` is a size row; a `source` may follow a generic record.

```toml
# case: conformance/cuprite/C51401_tolerance_missing__dielectric/
schema = 1
code = "C51401"
slug = "tolerance_missing"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:70"
message_contains = ["dielectric", ".x9z"]
witness = { text = ".x9z" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c1: generic.capacitor { c: 100nF +/- 10%, v: 16V, dielectric: .x9z, size: 0402 }
  unused { c1.p1, c1.p2 }: nc;
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c1: generic.capacitor { c: 100nF +/- 10%, v: 16V, dielectric: .x5r, size: 0402 }
  part c2: generic.capacitor { c: 10uF +/- 10%, v: 50V, dielectric: .x7r, size: 1812 } source "BOM r3"
  unused { c1.p1, c1.p2, c2.p1, c2.p2 }: nc;
}
```

### C50601 current_rating, off-board load on an output port (cuprite)

Rule: Rail load (7.11, decision N14-C69): a `Power.dc.out` port whose `vin` role is a rail member adds its authored `i` to the rail load in every mode.

```toml
# case: conformance/cuprite/C50601_current_rating__out_port_load/
schema = 1
code = "C50601"
slug = "current_rating"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "run", "rating"]
witness = { element = "u1.out", mode = "run" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  port j1: Power.dc.in { v_oc: 3.6Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port out3v3: Power.dc.out { i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, out3v3.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { out3v3.vin }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  port j1: Power.dc.in { v_oc: 3.6Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port out3v3: Power.dc.out { i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, out3v3.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { out3v3.vin }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C51501 rail_unprobed, a port role is no probe (cuprite)

Rule: E15 (7.5, decision N14-C71): a position of a declared `connector` on a rail counts as a `.pad` probe; a port role does not.

```toml
# case: conformance/cuprite/C51501_rail_unprobed__connector_position/
schema = 1
code = "C51501"
slug = "rail_unprobed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:8"
message_contains = ["v3v3", "testpoint"]
witness = { rail = "v3v3" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_load;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  connector j3: fx_hdr3 { side: .top }
  rail v3v3 from j1.vin { u2.vdd, j3.2 }
  unused { j3.1, j3.3 }: nc;
}
```

### C50301 driver_contention, FPGA output on a ground (cuprite)

Rule: E3 (7.5, 7.6, decision N14-C72): an `fpga_if` port of direction `out` bound to a ball that is a member of a rail or ground is contention with that rail.

```toml
# case: conformance/cuprite/C50301_driver_contention__fpga_ball_on_rail/
schema = 1
code = "C50301"
slug = "driver_contention"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:15:50"
message_contains = ["fpga_if.led0", "gnd"]
witness = { a = "fpga_if.led0", rail = "gnd" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
use galena:top.interface as fpga_if;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in18;
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  rail v1v8 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }
  testpoint tp_1v8: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  unused { fpga.b0_2 }: nc;
  ref gnd: ground { j1.gnd, fpga.gnd, fpga.b0_1, fpga_if.led0 }
  unused { a.i }: nc;
}
```

refuse/carries/carries.toml:
```toml
interface = { writer = "galena:top", ports = { led0 = { dir = "out", io_standard = "LVCMOS18" } } }
```

accept/src/board.cup:
```cuprite
use galena:top.interface as fpga_if;

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part fpga: fx_fpga;
  part a: fx_in18;
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  rail v1v8 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }
  testpoint tp_1v8: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  unused { fpga.b0_2 }: nc;
  ref gnd: ground { j1.gnd, fpga.gnd }
  net led: push_pull { fpga_if.led0, fpga.b0_1, a.i }
}
```

accept/carries/carries.toml:
```toml
interface = { writer = "galena:top", ports = { led0 = { dir = "out", io_standard = "LVCMOS18" } } }
```

### C53116 regulator_out_of_range (cuprite)

Rule: Regulator envelope (7.10, decision N14-C73): a linear regulator needs `v_in.lo - v_out.hi >= dropout.hi` at the rail's load; a 3.0 V cell under a 3.3 V LDO with 250 mV dropout is refused (note `dropout`).

```toml
# case: conformance/cuprite/C53116_regulator_out_of_range/
schema = 1
code = "C53116"
slug = "regulator_out_of_range"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "dropout"]
witness = { part = "u1", note = "dropout" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_ldo_env;
  part ld: fx_load;
  part c_o: generic.capacitor { c: 4.7uF +/- 10%, v: 10V, dielectric: .x5r, esr: 5mohm..=50mohm, size: 0805 } source "case fixture"
  port j1: Power.dc.in { v_oc: 3.0Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, ld.gnd, c_o.p2 }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { ld.vdd, c_o.p1 }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_ldo_env;
  part ld: fx_load;
  part c_o: generic.capacitor { c: 4.7uF +/- 10%, v: 10V, dielectric: .x5r, esr: 5mohm..=50mohm, size: 0805 } source "case fixture"
  port j1: Power.dc.in { v_oc: 3.7Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, ld.gnd, c_o.p2 }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { ld.vdd, c_o.p1 }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50201 undriven_input, safe net behind a latch (cuprite)

Rule: Safe loads (7.3, decision N14-C74): a driver whose facet states no `reset` state for its pin is taken as driving the other level in `firmware_absent`, so a `safe` net behind it is not at its off level.

```toml
# case: conformance/cuprite/C50201_undriven_input__safe_behind_latch/
schema = 1
code = "C50201"
slug = "undriven_input"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:7"
message_contains = ["heater_en", "firmware_absent"]
witness = { net = "heater_en", case = "firmware_absent" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_sr;
  part l: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd }
  rail v3v3 from j1.vin { u5.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net heater_en: push_pull { u5.q0, l.i } safe(off: low);
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u5: fx_sr_rst;
  part l: fx_in;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u5.gnd }
  rail v3v3 from j1.vin { u5.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net heater_en: push_pull { u5.q0, l.i } safe(off: low);
}
```

### Board-study re-check cases (decisions N14-C77..C85)

Cases of the nine findings of the board-study correction pass (`board_study/SUMMARY.md`, ticket ~5E5KJS4); the decision ids N14-C77..C85 are registered in DECISIONS.md. The fixture facets they add (`fx_buck_async`, `fx_diode_cc`, `fx_rn4`, `fx_nfet_ls`, `fx_mcu_uart`) are at the end of the fixture block above.

### C50401 supply_back_fed, catch diode on the switch node (cuprite)

Rule: Switch-node rail (7.3, decisions N14-C64, N14-C77): a converter switch node may hold the cathode of a catch diode whose anode is on a ground; with the anode on a rail the net is no switch node and `from l1.p2` names no source (note `from_not_source`).

```toml
# case: conformance/cuprite/C50401_supply_back_fed__catch_diode/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:14:8"
message_contains = ["v5", "from_not_source", "l1.p2"]
witness = { rail = "v5", note = "from_not_source" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_buck_async;
  part d1: fx_diode;
  part l1: generic.inductor { l: 22uH +/- 20%, i_sat: >= 1.5A, dcr: <= 100mohm, size: 1210 } source "case fixture"
  part ld: fx_load5;
  port j1: Power.dc.in { v_oc: 11Vdc..=13Vdc, i: 0A..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, ld.gnd }
  rail v12 from j1.vin { u1.in, d1.a }
  net sw: analog { u1.sw, d1.k, l1.p1 }
  rail v5 from l1.p2 { u1.fb, ld.vdd }
  testpoint tp_12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_buck_async;
  part d1: fx_diode;
  part l1: generic.inductor { l: 22uH +/- 20%, i_sat: >= 1.5A, dcr: <= 100mohm, size: 1210 } source "case fixture"
  part ld: fx_load5;
  port j1: Power.dc.in { v_oc: 11Vdc..=13Vdc, i: 0A..=1A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, ld.gnd, d1.a }
  rail v12 from j1.vin { u1.in }
  net sw: analog { u1.sw, d1.k, l1.p1 }
  rail v5 from l1.p2 { u1.fb, ld.vdd }
  testpoint tp_12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50401 supply_back_fed, diode-OR through one common-cathode part (cuprite)

Rule: Diode-OR (7.3, decision N14-C79): a common cathode feeds a rail once per element whose anode is on a rail; `from d1.k` names one source where two feed, `from [d1.k]` is the diode-OR.

```toml
# case: conformance/cuprite/C50401_supply_back_fed__dual_diode_or/
schema = 1
code = "C50401"
slug = "supply_back_fed"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:17:8"
message_contains = ["v5", "d1.k"]
witness = { rail = "v5", n = "2" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode_cc;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  rail va from j1.vin { d1.a1 }
  rail vb from j2.vin { d1.a2 }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from d1.k { u1.vdd }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_diode_cc;
  part u1: fx_load5;
  port j1: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 5.5Vdc..=5.7Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd }
  rail va from j1.vin { d1.a1 }
  rail vb from j2.vin { d1.a2 }
  testpoint tp_a: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_b: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v5 from [d1.k] { u1.vdd }
}
```

### C50303 net_type_mismatch, driver behind a resistor-array element (cuprite)

Rule: E3 net type (7.3, decisions N14-C62, N14-C78): an element of a resistor array is a two-terminal resistor on a series path, so the push-pull output behind `rn1` (`p1` to `p8`) makes the far net `push_pull`.

```toml
# case: conformance/cuprite/C50303_net_type_mismatch__resistor_array/
schema = 1
code = "C50303"
slug = "net_type_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:11:7"
message_contains = ["rx_in", "open_drain", "push_pull"]
witness = { net = "rx_in", type = "open_drain" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_out;
  part c: fx_in;
  part rn1: fx_rn4;
  unused { rn1.p2, rn1.p3, rn1.p4, rn1.p5, rn1.p6, rn1.p7 }: nc;
  net tx: push_pull { d.o, rn1.p1 }
  net rx_in: open_drain { rn1.p8, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d: fx_out;
  part c: fx_in;
  part rn1: fx_rn4;
  unused { rn1.p2, rn1.p3, rn1.p4, rn1.p5, rn1.p6, rn1.p7 }: nc;
  net tx: push_pull { d.o, rn1.p1 }
  net rx_in: push_pull { rn1.p8, c.i }
}
```

### C50303 net_type_mismatch, driver behind a level-shifting FET (cuprite)

Rule: E3 net type (7.3, decision N14-C80): a series-path FET whose gate is on a rail passes only the low level, so the push-pull output behind it is an `open_drain` driver of the far net, whose high level is the pull `r2` to `v3v3`.

```toml
# case: conformance/cuprite/C50303_net_type_mismatch__level_shifter/
schema = 1
code = "C50303"
slug = "net_type_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:20:7"
message_contains = ["din_hv", "push_pull", "open_drain"]
witness = { net = "din_hv", type = "push_pull" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_out18;
  part q1: fx_nfet_ls;
  part c: fx_in;
  part r1: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  part r2: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd }
  rail v1v8 from j1.vin { q1.g, r1.p1 }
  rail v3v3 from j2.vin { r2.p1 }
  testpoint tp_18: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_33: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net din_lv: push_pull { u1.o, q1.s, r1.p2 }
  net din_hv: push_pull { q1.d, r2.p2, c.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_out18;
  part q1: fx_nfet_ls;
  part c: fx_in;
  part r1: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  part r2: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd }
  rail v1v8 from j1.vin { q1.g, r1.p1 }
  rail v3v3 from j2.vin { r2.p1 }
  testpoint tp_18: Probe { net: v1v8, class: .pogo, side: .bottom }
  testpoint tp_33: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net din_lv: push_pull { u1.o, q1.s, r1.p2 }
  net din_hv: open_drain { q1.d, r2.p2, c.i }
}
```

### C50302 pull_wrong, program pull on a peripheral input (cuprite)

Rule: E3 pull paths (7.3 `af`, decision N14-C81): a member bound to a peripheral input row with the suffix `pull(up)` counts the facet internal pull as `gpio.in_pu` does; bound `as usart1.rx` alone the open-drain net has no pull path.

```toml
# case: conformance/cuprite/C50302_pull_wrong__peripheral_pull/
schema = 1
code = "C50302"
slug = "pull_wrong"
emitter = "cuprite"
stage = 5
also_allow = ["C50201"]
[[refuse]]
at = "src/board.cup:13:7"
message_contains = ["lin_rx", "pull path"]
witness = { net = "lin_rx", n = "0" }
[accept]
allow = ["C50201"]
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_uart;
  part u3: fx_od;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net lin_rx: open_drain { u3.o, u2.pa10 as usart1.rx }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u2: fx_mcu_uart;
  part u3: fx_od;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  rail v3v3 from j1.vin { u2.vdd }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  net lin_rx: open_drain { u3.o, u2.pa10 as usart1.rx pull(up) }
}
```

### C50101 unconnected_pin, required port role left open (cuprite)

Rule: E1 (7.6, decision N14-C82): every required role of a board port is a member or `no_connect`; a self-powered `Usb.device` that never senses VBUS writes `unused { usb.vbus }: nc;`.

```toml
# case: conformance/cuprite/C50101_unconnected_pin__port_role/
schema = 1
code = "C50101"
slug = "unconnected_pin"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:8:8"
message_contains = ["usb.vbus", "connected to nothing"]
witness = { pin = "vbus", port = "usb" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx1: fx_rx;
  part rx2: fx_rx;
  port usb: Usb.device { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench host, case fixture") }
  ref gnd: ground { usb.gnd, rx1.gnd, rx2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net usb_dp: analog { usb.dp, rx1.i }
  net usb_dn: analog { usb.dn, rx2.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part rx1: fx_rx;
  part rx2: fx_rx;
  port usb: Usb.device { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench host, case fixture") }
  ref gnd: ground { usb.gnd, rx1.gnd, rx2.gnd }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
  net usb_dp: analog { usb.dp, rx1.i }
  net usb_dn: analog { usb.dn, rx2.i }
  unused { usb.vbus }: nc;
}
```

### C50601 current_rating, off-board load on a project-proto power role (cuprite)

Rule: Rail load (7.6, 7.11, decision N14-C83): a project-proto `power` role on a port of the face its `from` names is a load member of its rail and adds the port's authored `i`.

```toml
# case: conformance/cuprite/C50601_current_rating__project_power_role/
schema = 1
code = "C50601"
slug = "current_rating"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:8"
message_contains = ["u1", "run", "rating"]
witness = { element = "u1.out", mode = "run" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
proto Tap {
  electrical {
    faces: [supply, sink],
    roles: { vout: { kind: power, from: supply }, gnd: { kind: ground } },
  }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  port j1: Power.dc.in { v_oc: 3.6Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port tap: Tap.supply { i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, tap.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { tap.vout }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
proto Tap {
  electrical {
    faces: [supply, sink],
    roles: { vout: { kind: power, from: supply }, gnd: { kind: ground } },
  }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg150;
  port j1: Power.dc.in { v_oc: 3.6Vdc..=4.2Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  port tap: Tap.supply { i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, tap.gnd }
  rail vbat from j1.vin { u1.in }
  rail v3v3 from u1.out { tap.vout }
  testpoint tp_vbat: Probe { net: vbat, class: .pogo, side: .bottom }
  testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C53207 mate_role_mismatch, crossed role meeting itself (cuprite)

Rule: Mate check (7.2, 7.6, decision N14-C84): in a one-face kind with `cross: { tx: rx }` a mated position joins `tx` of one end to `rx` of the other; position 1 joining `tx` to `tx` is two faces of one direction.

```toml
# case: conformance/cuprite/C53207_mate_role_mismatch__crossed_roles/
schema = 1
code = "C53207"
slug = "mate_role_mismatch"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/system.cup:7:5"
message_contains = ["m1", "tx"]
witness = { m = "m1", p = "1" }
[accept]
allow = ["C50101"]
```

refuse/src/boards.cup:
```cuprite
proto Link {
  electrical {
    faces: [node],
    roles: { tx: { kind: signal, from: node, type: push_pull }, rx: { kind: signal, from: peer, type: push_pull }, gnd: { kind: ground } },
    cross: { tx: rx },
  }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port link: Link.node on fx_hdr3.receptacle(3) { transient: none(because: "bench harness, case fixture"), pins { tx: 1, rx: 2, gnd: 3 } }
  todo;
}

board far rev a {
    port link: Link.node on fx_hdr3.plug(3) { transient: none(because: "bench harness, case fixture"), pins { tx: 1, rx: 2, gnd: 3 } }
    todo;
}
```

refuse/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:far@a as far;

system s rev a {
    board main: t;
    board other: far;
    mate m1: other.link <-> main.link;
}
```

accept/src/boards.cup:
```cuprite
proto Link {
  electrical {
    faces: [node],
    roles: { tx: { kind: signal, from: node, type: push_pull }, rx: { kind: signal, from: peer, type: push_pull }, gnd: { kind: ground } },
    cross: { tx: rx },
  }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  port link: Link.node on fx_hdr3.receptacle(3) { transient: none(because: "bench harness, case fixture"), pins { tx: 1, rx: 2, gnd: 3 } }
  todo;
}

board far rev a {
    port link: Link.node on fx_hdr3.plug(3) { transient: none(because: "bench harness, case fixture"), pins { tx: 2, rx: 1, gnd: 3 } }
    todo;
}
```

accept/src/system.cup:
```cuprite
use cuprite:t@a as t;
use cuprite:far@a as far;

system s rev a {
    board main: t;
    board other: far;
    mate m1: other.link <-> main.link;
}
```

### C50101 unconnected_pin, module Signal port role left open (cuprite)

Rule: E1 (7.3, 7.6, decisions N14-C75, N14-C85): a `Signal` port has the one role `sig`; an instance's `ch.din.sig` is a member of a parent net, else it is an unconnected pin.

```toml
# case: conformance/cuprite/C50101_unconnected_pin__module_signal_role/
schema = 1
code = "C50101"
slug = "unconnected_pin"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:13:8"
message_contains = ["ch.din.sig", "connected to nothing"]
witness = { pin = "sig", port = "ch.din" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
module chan() {
  port din: Signal.in { transient: none(because: "board-internal, case fixture") }
  part c: fx_in;
  net d_in: push_pull { din.sig, c.i }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_out;
  inst ch = chan();
  unused { u1.o }: nc;
}
```

accept/src/board.cup:
```cuprite
module chan() {
  port din: Signal.in { transient: none(because: "board-internal, case fixture") }
  part c: fx_in;
  net d_in: push_pull { din.sig, c.i }
}

board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_out;
  inst ch = chan();
  net d: push_pull { u1.o, ch.din.sig }
}
```

### C50501 pin_voltage, FET channel short of its rated gate drive (cuprite)

Rule: E5 and 7.10 (decision N14-C86): a FET channel is `rds_on` only at a gate drive at or above the `vgs` its row is stated at; the gate tied to ground gives `|v_gs|` 4.75 V..=5.25 V, so `fx_pfet_std` conducts by its 2.5 V row (up to 800 mohm, not the 10 V row), and at 1 A the switched rail drops to 3.95 V, below the 4.5 V `operating` low end of `u2.vdd`.

```toml
# case: conformance/cuprite/C50501_pin_voltage__fet_vgs_row/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u2.vdd", "operating", "run"]
witness = { pin = "u2.vdd", limit = "operating" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_pfet_std;
  part u2: fx_load5_1a;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0A..=2A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.g, u2.gnd }
  rail v5 from j1.vin { q1.s }
  rail v5_sw from q1.d { u2.vdd }
  testpoint tp_v5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_sw: Probe { net: v5_sw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_pfet_ll;
  part u2: fx_load5_1a;
  port j1: Power.dc.in { v_oc: 4.75Vdc..=5.25Vdc, i: 0A..=2A, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.g, u2.gnd }
  rail v5 from j1.vin { q1.s }
  rail v5_sw from q1.d { u2.vdd }
  testpoint tp_v5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_sw: Probe { net: v5_sw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage, gate-source pair row (cuprite)

Rule: E5 pair rows (7.3 `ratings`, decision N14-C87): a P-FET high-side switch on a 24 V rail with its gate tied to ground has `V(g) - V(s)` = -26 V..=-22 V, outside the `vgs` pair row `-20V..=20V` of `fx_pfet_g20`; no per-pin row sees it.

```toml
# case: conformance/cuprite/C50501_pin_voltage__pin_pair/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["q1", "vgs", "abs_max"]
witness = { part = "q1", row = "vgs", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_pfet_g20;
  part u2: fx_load24;
  port j1: Power.dc.in { v_oc: 22Vdc..=26Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.g, u2.gnd }
  rail v24 from j1.vin { q1.s }
  rail v24_sw from q1.d { u2.vdd }
  testpoint tp_v24: Probe { net: v24, class: .pogo, side: .bottom }
  testpoint tp_sw: Probe { net: v24_sw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_pfet_g30;
  part u2: fx_load24;
  port j1: Power.dc.in { v_oc: 22Vdc..=26Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.g, u2.gnd }
  rail v24 from j1.vin { q1.s }
  rail v24_sw from q1.d { u2.vdd }
  testpoint tp_v24: Probe { net: v24, class: .pogo, side: .bottom }
  testpoint tp_sw: Probe { net: v24_sw, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage, supply pin read against its ground (cuprite)

Rule: E5 (7.3 `ratings`, decision N14-C87): a pin row is read against the part's `v_ref`, its one ground pin, never "relative to its own rail" (which would make a supply pin read 0 V on any rail); the 1.8 V core pin on a 3.3 V rail leaves its `-0.3V..=2.1V` `abs_max` row.

```toml
# case: conformance/cuprite/C50501_pin_voltage__ground_ref/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:9:28"
message_contains = ["u1.vcore", "abs_max"]
witness = { pin = "u1.vcore", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_core18;
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd }
  rail vcore from j1.vin { u1.vcore }
  testpoint tp_core: Probe { net: vcore, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_core18;
  port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd }
  rail vcore from j1.vin { u1.vcore }
  testpoint tp_core: Probe { net: vcore, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage, capacitor rated voltage (cuprite)

Rule: E5 two-terminal ratings (decision N14-C88): the voltage across every two-terminal part with a voltage rating lies inside it at every case point; a 6.3 V capacitor across a 12 V rail is refuted at the steady point, with no supply event needed.

```toml
# case: conformance/cuprite/C50501_pin_voltage__cap_rated/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["c1", "v", "abs_max"]
witness = { part = "c1", row = "v", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c1: fx_cap_10u_6v3;
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, c1.p2 }
  rail v12 from j1.vin { c1.p1 }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part c1: fx_cap_10u_25v;
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, c1.p2 }
  rail v12 from j1.vin { c1.p1 }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage, TVS stand-off below the rail (cuprite)

Rule: E5 two-terminal ratings (decision N14-C88): a `tvs` reverse voltage is read against its stand-off `v_r` at every case point outside a supply event; a 5 V stand-off clamp across a 12 V rail conducts in normal operation.

```toml
# case: conformance/cuprite/C50501_pin_voltage__tvs_standoff/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["d1", "v_r"]
witness = { part = "d1", row = "v_r", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_tvs_sa5;
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d1.a }
  rail v12 from j1.vin { d1.k }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part d1: fx_tvs_sa15;
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, d1.a }
  rail v12 from j1.vin { d1.k }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50103 internal_node_split, internal node split across nets (cuprite)

Rule: E1 (7.3b `paths` `join` rows, which replace `internal_nodes`; decision N14-C89): the pins of one internal node of a package (the four drain pins of an SO-8 FET) are on one net; drain pin `d4` on `gnd` while `d1`..`d3` are on `sw` shorts the switch node to ground inside the part.

```toml
# case: conformance/cuprite/C50103_internal_node_split/
schema = 1
code = "C50103"
slug = "internal_node_split"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:50"
message_contains = ["q1", "d4"]
witness = { part = "q1" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_nfet_so8;
  part u1: fx_out;
  part r_load: generic.resistor { r: 100ohm +/- 5%, size: 2512 } source "case fixture"
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.s1, q1.s2, q1.s3, q1.d4 }
  rail v12 from j1.vin { r_load.p1 }
  net sw: analog { r_load.p2, q1.d1, q1.d2, q1.d3 }
  net gate: push_pull { u1.o, q1.g }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part q1: fx_nfet_so8;
  part u1: fx_out;
  part r_load: generic.resistor { r: 100ohm +/- 5%, size: 2512 } source "case fixture"
  port j1: Power.dc.in { v_oc: 11.4Vdc..=12.6Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, q1.s1, q1.s2, q1.s3 }
  rail v12 from j1.vin { r_load.p1 }
  net sw: analog { r_load.p2, q1.d1, q1.d2, q1.d3, q1.d4 }
  net gate: push_pull { u1.o, q1.g }
  testpoint tp_v12: Probe { net: v12, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50601 current_rating, load through a downstream regulator (cuprite)

Rule: Rail load (7.11, decision N14-C90): a regulator's input pin carries the input current of the rail it sources; `v5` carries `u3` (60mA..=80mA) and `u2`'s input (`v3v3` load 60mA..=80mA plus `i_q` up to 60uA), up to 160.06 mA against the 100 mA `i_max` of `fx_reg5_100`.

```toml
# case: conformance/cuprite/C50601_current_rating__regulator_cascade/
schema = 1
code = "C50601"
slug = "current_rating"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:6:8"
message_contains = ["u1", "run", "rating"]
witness = { element = "u1.out", mode = "run" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg5_100;
  part u2: fx_reg33_lin;
  part u3: fx_load5;
  part u4: fx_load;
  port j1: Power.dc.in { v_oc: 9Vdc..=12Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd, u3.gnd, u4.gnd }
  rail vin from j1.vin { u1.in }
  rail v5 from u1.out { u2.in, u3.vdd }
  rail v3v3 from u2.out { u4.vdd }
  testpoint tp_vin: Probe { net: vin, class: .pogo, side: .bottom }
  testpoint tp_v5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_v3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_reg5_200;
  part u2: fx_reg33_lin;
  part u3: fx_load5;
  part u4: fx_load;
  port j1: Power.dc.in { v_oc: 9Vdc..=12Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, u1.gnd, u2.gnd, u3.gnd, u4.gnd }
  rail vin from j1.vin { u1.in }
  rail v5 from u1.out { u2.in, u3.vdd }
  rail v3v3 from u2.out { u4.vdd }
  testpoint tp_vin: Probe { net: vin, class: .pogo, side: .bottom }
  testpoint tp_v5: Probe { net: v5, class: .pogo, side: .bottom }
  testpoint tp_v3v3: Probe { net: v3v3, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50501 pin_voltage, pull-up across independent ramping rails (cuprite)

Rule: E5 with a `ramping` rail (7.10, 7.3, decision N14-C91): a ramping rail is one affine source shared by its members and by every limit that tracks it, so a pull-up to the receiver's own rail stays inside `V(vdd) + 0.3V` while that rail ramps (accept); pulled up to an independent rail `vb`, the input sits at 3.4 V while `va` ramps from 0 V (refuse).

```toml
# case: conformance/cuprite/C50501_pin_voltage__ramping_rail/
schema = 1
code = "C50501"
slug = "pin_voltage"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:14:28"
message_contains = ["u1.i", "abs_max"]
witness = { pin = "u1.i", limit = "abs_max" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_in_rail;
  part u3: fx_load;
  part r1: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd, u3.gnd }
  rail va from j1.vin { u1.vdd }
  rail vb from j2.vin { r1.p1, u3.vdd }
  net sig: analog { r1.p2, u1.i }
  testpoint tp_va: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_vb: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_in_rail;
  part u3: fx_load;
  part r1: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"
  port j1: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }
  ref gnd: ground { j1.gnd, j2.gnd, u1.gnd, u3.gnd }
  rail va from j1.vin { u1.vdd, r1.p1 }
  rail vb from j2.vin { u3.vdd }
  net sig: analog { r1.p2, u1.i }
  testpoint tp_va: Probe { net: va, class: .pogo, side: .bottom }
  testpoint tp_vb: Probe { net: vb, class: .pogo, side: .bottom }
  testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }
}
```

### C50301 driver_contention, two outputs on an analog net (cuprite)

Rule: E3 on an `analog` net (7.3, decision N14-C92): two members whose facets state an output `drive` model (two op-amp outputs) on one net are contention unless `arbitrated_by` names the party that keeps one disabled; E2 and E8 still do not read the net.

```toml
# case: conformance/cuprite/C50301_driver_contention__analog_net/
schema = 1
code = "C50301"
slug = "driver_contention"
emitter = "cuprite"
stage = 5
[[refuse]]
at = "src/board.cup:10:30"
message_contains = ["u1.out", "u2.out", "aout"]
witness = { net = "aout", a = "u1.out", b = "u2.out" }
[accept]
allow = []
```

refuse/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_opamp_out;
  part u2: fx_opamp_out;
  part u3: fx_ain;
  part u4: fx_ain;
  net aout: analog { u1.out, u2.out, u3.i, u4.i }
}
```

accept/src/board.cup:
```cuprite
board t rev a {
  boundary { temp_amb: -20degC..=60degC source "case fixture" }
  derating: none;
  layout: none source "case fixture";
  power_mode run;
  part u1: fx_opamp_out;
  part u2: fx_opamp_out;
  part u3: fx_ain;
  part u4: fx_ain;
  net aout: analog { u1.out, u3.i }
  net bout: analog { u2.out, u4.i }
}
```
