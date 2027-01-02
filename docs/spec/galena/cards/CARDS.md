# galena conformance cards

Status: current

One conformance card per diagnostic code galena emits, fills a role for, or is the subject of ([6.13](../6_13_diagnostics.md) lists the codes and the card id of each); bug-class codes carry their mined evidence.

Card fields: bug class (title), evidence (`[A] <repo>@<commit>` mined first-hand, `[B] <document>` primary, or the rule section when no commit is mined), naive galena (the `refuse/` workspace source), expected diagnostic (`<code> <slug>`, emitting layer, primary span), correct galena (the `accept/` workspace: the naive source with the one fix applied), why the lithos spelling is better, and the machine-readable test stanza.

Case layout (conformance format, fixed fields): `conformance/<product>/<code>_<slug>/` holds `refuse/` (a minimal workspace: `lithos.toml`, `src/main.gln`, and the `use`d carries under `refuse/carries/` in a fixture form of lithos 11.11; a `proofs` key holds no carry, lithos 11.11), `accept/` (the same workspace with the one fix), `expect.toml` (the stanza) and `card.md` (this card). `<product>` is `galena` when galena emits the code, `lithos` when the kernel emits it; a kernel-emitted case whose code another product already cases takes the directory suffix `__galena`, and a kernel code whose only case is galena's takes its unqualified `CODES.md` path (lithos 11.11 rules 2 and 3; decision GA-32). A case passes when `lithos check --format json` on `refuse/` emits exactly one diagnostic with that code at `at`, whose message contains every `message_contains` entry and whose witness fields match, and on `accept/` emits none of that code (others only if listed in `allow`). Line and column in `at` count from the first line of the naive source as printed here, in the file `at` names (`src/main.gln` unless the card names another file). Module declarations use the header form of [6.3](../6_3_module_inst_state_protocols.md) (ports in the header, an input port written without a direction word, a proto port typed by its proto name).

Shared fixtures. "The fabric fixture" is a second source file `src/fabric.gln` holding the `use cuprite:esc_f@r1.board_netlist as board;`, `fabric { .. }` and `reset_group all_rst { sys_rst, cap_rst }` lines of [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) verbatim (`sys` 100MHz and `cap` 200MHz from one PLL on the `100MHz +/- 50ppm` oscillator, kit `galena:kit.lattice.ecp5@0`), plus the `board_netlist`, `pin_map` and `power_modes` carries of `cuprite:esc_f@r1` as `carries/cuprite_esc_f_r1_<kind>.json` (a case's file of that name replaces the fixture's), written once under `conformance/galena/_fixtures/fabric/` and copied into every case that names it. A card whose Fixtures line names a different check verb (`lithos check --release`) runs that verb with `--format json`. "The bus fixture" is the workspace package `esc_f_bus`, source under `conformance/galena/_fixtures/esc_f_bus/`, copied into a case that `use`s it: `proto Axil` (the AXI4-Lite read and write channels with its `model`, 6.5) and `module link#(f_sck_max: Hz)(sck: bool at async(sck), cs_n: bool at async(cs_n), mosi: bool at async(mosi), miso: out bool, bus: out Axil) on sys`, the oversampling SPI register-link slave of 6.11.2, every input through `ff_sync` (6.7), stating `require miso_return` as the return-path bound of 6.7, `(s_sync + 2) * T_sys.hi + t_in.hi + fpga.io.t_co.hi + t_rt.hi + master.spi.t_su.hi <= T_pin.lo / 2`, over the `esc_f` facts. "The math fixture" is the workspace package `esc_f_math`, source under `conformance/galena/_fixtures/esc_f_math/`, copied into a case that `use`s it: the four `fn`s of the 6.11.2 table with the signatures printed there, every narrowing `.to(<return type>, .sat, .round_half_even)`.

## Conformance cards

### A1. `G22301 fixed_point_rounding_missing`
- Bug class: Narrowing a fixed-point value with an implicit rounding mode.
- Evidence: (no mined commit; rule from 6.2, No width inference).
- Naive galena (`refuse/src/main.gln`):
```galena
module scale(x: fixed<i15, frac: 12>, y: out fixed<i10, frac: 8>) on sys side controller {
    let acc = x * x;                          // fixed<i30, frac: 24>
    y = acc.to(fixed<i10, frac: 8>, .sat);                 // round argument missing
}
```
- Expected: `G22301 fixed_point_rounding_missing`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:3:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module scale(x: fixed<i15, frac: 12>, y: out fixed<i10, frac: 8>) on sys side controller {
    let acc = x * x;                          // fixed<i30, frac: 24>
    y = acc.to(fixed<i10, frac: 8>, .sat, .round_half_even);
}
```
- Why better: The rounding direction sets the DC bias of every narrowed sample; naming it makes the bias a reviewed choice instead of a tool default.
- Test stanza (`conformance/galena/G22301_fixed_point_rounding_missing/expect.toml`):
```toml
schema = 1
code = "G22301"
slug = "fixed_point_rounding_missing"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:3:9"
message_contains = ["round", ".trunc", ".round_half_even"]
witness = {}
[accept]
allow = []
```

### A2. `G22302 turn_mixed_with_int`
- Bug class: Adding a plain integer to a wrapping angle.
- Evidence: (no mined commit; rule from 6.2, Types).
- Naive galena (`refuse/src/main.gln`):
```galena
module angle(theta: turn<16>, theta_ref: turn<16>, err: out dturn<16>) on sys side controller {
    err = theta - 3;                          // int mixed into a binary angle
}
```
- Expected: `G22302 turn_mixed_with_int`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:2:11`.
- Correct galena (`accept/src/main.gln`):
```galena
module angle(theta: turn<16>, theta_ref: turn<16>, err: out dturn<16>) on sys side controller {
    err = theta - theta_ref;                  // dturn<16>, wraps by definition
}
```
- Why better: An integer added to a binary angle silently means 3 LSB, not 3 degrees or 3 radians; only angle-typed operands make the unit explicit.
- Test stanza (`conformance/galena/G22302_turn_mixed_with_int/expect.toml`):
```toml
schema = 1
code = "G22302"
slug = "turn_mixed_with_int"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:11"
message_contains = ["turn<16>", "int"]
witness = {}
[accept]
allow = []
```

### A3. `G22303 spi_rate_exceeds_facet`
- Bug class: Clocking an off-chip SPI ADC faster than its datasheet allows.
- Evidence: [A] WangXuan95/FPGA-FOC@84188c6 (an AD7928 reader shifted MISO on the wrong SCK level: SPI timing belongs to the part facet, not to hand-written logic).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module adc_rd(sck: out bool, cs_n: out bool, mosi: out bool, miso: bool at async(miso)) on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 50MHz)(sck: sck, cs_n: cs_n, mosi: mosi, miso: miso, start: pwm.valley);
}
```
- Fixtures: the fabric fixture; `refuse/carries/cuprite_esc_f_r1_board_netlist.json`: part `adc0` with an `adc` facet `spi.f_sck_max = 20MHz..=20MHz`, `channels = 2`, `t_acq`, `t_conv`; `power_modes` with `drive(f_pwm: 20kHz, align: .center)`.
- Expected: `G22303 spi_rate_exceeds_facet`, layer galena stage 2 (std.spi_adc parameters against the cuprite facet), emitter `galena`, at `src/main.gln:5:48`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module adc_rd(sck: out bool, cs_n: out bool, mosi: out bool, miso: bool at async(miso)) on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(sck: sck, cs_n: cs_n, mosi: mosi, miso: miso, start: pwm.valley);
}
```
- Why better: The datasheet limit is read from the same facet the board was built with, so a part swap re-checks the SPI rate instead of failing on the bench.
- Test stanza (`conformance/galena/G22303_spi_rate_exceeds_facet/expect.toml`):
```toml
schema = 1
code = "G22303"
slug = "spi_rate_exceeds_facet"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:5:48"
message_contains = ["f_sck", "f_sck_max"]
witness = { f_sck = "50MHz", f_sck_max_lo = "20MHz" }
[accept]
allow = []
```

### A4. `G30302 event_from_uncommitted`
- Bug class: A timer wrap derived by equality against a register the bus can move mid-period.
- Evidence: [A] stnolting/neorv32@51ad829 (`cmp_top <= '1' when cnt = top`: with a runtime-writable TOP set below the running count the compare never fired and the counter ran a full 2^16 wrap).
- Naive galena (`refuse/src/main.gln`):
```galena
module timer(bus: Apb3, top_hit: out event<sys>) on sys {
    regmap regs on bus { top: u16 rw; }
    impl { state cnt: u16 = 0; cnt +%= 1; }
    top_hit = cnt == regs.top;                // regs.top writable without a commit
}
```
- Expected: `G30302 event_from_uncommitted`, layer galena stage 3 (events), emitter `galena`, at `src/main.gln:4:15`.
- Correct galena (`accept/src/main.gln`):
```galena
module timer(bus: Apb3, top_hit: out event<sys>) on sys {
    regmap regs on bus { top: u16 rw commit at top_hit; }
    impl { state cnt: u16 = 0; cnt +%= 1; }
    top_hit = cnt == regs.top;                // regs.top loads only at top_hit
}
```
- Why better: Committing the limit at the wrap edge means the compare never sees a limit that moved below the running count.
- Test stanza (`conformance/galena/G30302_event_from_uncommitted/expect.toml`):
```toml
schema = 1
code = "G30302"
slug = "event_from_uncommitted"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:4:15"
message_contains = ["regs.top", "commit at"]
witness = {}
[accept]
allow = []
```

### A5. `G30303 commit_group_split_domains`
- Bug class: An atomic register group whose fields commit in two clock domains.
- Evidence: (no mined commit; rule from 6.8, Commit holds, group row, and CANON K25).
- Naive galena (`refuse/src/main.gln`):
```galena
module gains(bus: Apb3, step_done: event<sys>, cap_evt: event<cap> at cap) on sys side controller {
    regmap regs on bus {
        kp: fixed<i16, frac: 12> rw commit at step_done group g1;
        ki: fixed<i16, frac: 12> rw commit at cap_evt group g1;   // same group, other event and domain
    }
}
```
- Fixtures: the fabric fixture (`sys`, `cap`).
- Expected: `G30303 commit_group_split_domains`, layer galena stage 3 (commit groups), emitter `galena`, at `src/main.gln:4:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module gains(bus: Apb3, step_done: event<sys>, cap_evt: event<cap> at cap) on sys side controller {
    regmap regs on bus {
        kp: fixed<i16, frac: 12> rw commit at step_done group g1;
        ki: fixed<i16, frac: 12> rw commit at step_done group g1;
    }
}
```
- Why better: A group is atomic only if one event edge loads it; two domains would reintroduce the torn multi-word update the group exists to prevent.
- Test stanza (`conformance/galena/G30303_commit_group_split_domains/expect.toml`):
```toml
schema = 1
code = "G30303"
slug = "commit_group_split_domains"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:4:9"
message_contains = ["g1", "sys", "cap"]
witness = {}
[accept]
allow = []
```

### A6. `G50301 solver_step_overrun`
- Bug class: A generated plant solver whose schedule does not fit its step.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, rule L3).
- Naive galena (`refuse/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 100ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 1), modes: table)
    encloses within(derived);
```
- Fixtures: `refuse/carries/cuprite_esc_f_drive_a_fit2.json` (`Plant@1`, `Fit@1`); `step_dom` at 100 MHz.
- Expected: `G50301 solver_step_overrun`, layer galena stage 5 (solver lowering budget), emitter `galena`, at `src/main.gln:2:86`.
- Correct galena (`accept/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Why better: A solver that overruns its step silently stretches simulated time; checking latency against `ts.cycles_in(step_dom, .down)` refuses it at build.
- Test stanza (`conformance/galena/G50301_solver_step_overrun/expect.toml`):
```toml
schema = 1
code = "G50301"
slug = "solver_step_overrun"
emitter = "galena"
stage = 5
[[refuse]]
at = "src/main.gln:2:86"
message_contains = ["latency", "ts"]
witness = { latency_cycles = "40", budget_cycles = "10" }
[accept]
allow = []
```

### A7. `G50401 output_unregistered`
- Bug class: A PWM pin driven by combinational logic.
- Evidence: [A] enjoy-digital/litex@7b5515c and [A] lowRISC/opentitan@86db2898 (combinational PWM outputs glitched at reset or on shared-register writes; both fixed by registering every output).
- Naive galena (`refuse/src/main.gln`):
```galena
module pwm1(duty: fixed<u16, frac: 16>, out_a: out bool) on sys {
    impl { state count: u16 = 0; count +%= 1;
           out_a = count < duty; }           // comparator straight to the pin
}
```
- Expected: `G50401 output_unregistered`, layer galena stage 5 (I/O rules), emitter `galena`, at `src/main.gln:3:12`.
- Correct galena (`accept/src/main.gln`):
```galena
module pwm1(duty: fixed<u16, frac: 16>, out_a: out bool) on sys {
    impl { state count: u16 = 0; count +%= 1;
           state out_q: bool = false; out_q = count < duty; out_a = out_q; }
}
```
- Why better: A registered output cannot glitch between clock edges, which is what a gate driver sees as a spurious pulse.
- Test stanza (`conformance/galena/G50401_output_unregistered/expect.toml`):
```toml
schema = 1
code = "G50401"
slug = "output_unregistered"
emitter = "galena"
stage = 5
[[refuse]]
at = "src/main.gln:3:12"
message_contains = ["out_a", "register"]
witness = {}
[accept]
allow = []
```

### A8. `G60401 range_unprovable`
- Bug class: A fixed-point accumulator whose range cannot be proved at its declared width.
- Evidence: [A] chmousset/hmmc@51fbd17 (a float-to-fixed range formula was wrong and was corrected with added asserts; Q-format range bookkeeping by hand fails).
- Naive galena (`refuse/src/main.gln`):
```galena
module integ(e: fixed<i15, frac: 12>, step_done: event<sys>, y: out fixed<i16, frac: 12>) on sys side controller {
    model { state acc: fixed<i16, frac: 12> = 0; action step when step_done { acc = acc + e; } }   // unbounded sum
}
```
- Expected: `G60401 range_unprovable`, layer galena stage 6 (interval widths), emitter `galena`, at `src/main.gln:2:67`.
- Correct galena (`accept/src/main.gln`):
```galena
module integ(e: fixed<i15, frac: 12>, step_done: event<sys>, y: out fixed<i16, frac: 12>) on sys side controller {
    model { state acc: fixed<i16, frac: 12> = 0 sat(-8.0, 8.0); action step when step_done { acc = (acc + e).to(fixed<i16, frac: 12>, .sat, .trunc); } }
}
```
- Why better: The width is either proved from intervals or the compiler names the sufficient width; nothing is guessed.
- Test stanza (`conformance/galena/G60401_range_unprovable/expect.toml`):
```toml
schema = 1
code = "G60401"
slug = "range_unprovable"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:67"
message_contains = ["acc", "width"]
witness = {}
[accept]
allow = []
```

### A9. `G60402 step_too_coarse`
- Bug class: A plant solver step too coarse for the switching frequency it must resolve.
- Evidence: [B] Typhoon HIL documentation, FAQ on the simulation time step (N > 10 acceptable, N > 100 high fidelity).
- Naive galena (`refuse/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 10us, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Fixtures: as `G50301 solver_step_overrun`, controller carrier 20 kHz.
- Expected: `G60402 step_too_coarse`, layer galena stage 6 (solver lowering, carrier/step ratio), emitter `galena`, at `src/main.gln:2:60`.
- Correct galena (`accept/src/main.gln`):
```galena
module pmsm_plant(gates: bits<6> at cap_dom, i_abc: out vec<fixed<i15, frac: 12>, 3>) on step_dom side plant
    lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
    encloses within(derived);
```
- Why better: Below ten steps per carrier period the rig cannot represent the switching ripple the controller is tested against.
- Test stanza (`conformance/galena/G60402_step_too_coarse/expect.toml`):
```toml
schema = 1
code = "G60402"
slug = "step_too_coarse"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:60"
message_contains = ["carrier", "ts", "10"]
witness = { ratio = "5" }
[accept]
allow = []
```

### A10. `G60404 capture_overflow_unhandled`
- Bug class: An edge-capture module whose overflow event is left unread.
- Evidence: (no mined commit; rule from 6.11.1.9).
- Naive galena (`refuse/src/main.gln`):
```galena
module hall_cap(hall: bool at async(hall), edges: out ts_edge<step_dom>) on step_dom {
    inst cap = std.capture#(res: cap_dom, k: 2)(hall);
    edges = cap.edges;                        // cap.overflow left unconnected
}
```
- Expected: `G60404 capture_overflow_unhandled`, layer galena stage 6 (edge capture), emitter `galena`, at `src/main.gln:2:16`.
- Correct galena (`accept/src/main.gln`):
```galena
module hall_cap(hall: bool at async(hall), edges: out ts_edge<step_dom>, ovf: out event<step_dom>) on step_dom {
    inst cap = std.capture#(res: cap_dom, k: 2)(hall);
    edges = cap.edges;
    ovf = cap.overflow;                       // counted by the consumer, visible to firmware
}
```
- Why better: More than `k` edges in a step is a real event on a noisy hall line; it must be counted, never dropped silently.
- Test stanza (`conformance/galena/G60404_capture_overflow_unhandled/expect.toml`):
```toml
schema = 1
code = "G60404"
slug = "capture_overflow_unhandled"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:16"
message_contains = ["overflow"]
witness = {}
[accept]
allow = []
```

### A11. `G70201 rig_logic_in_release`
- Bug class: A plant model or emulator reaching a release bitstream.
- Evidence: (no mined commit; rule from 6.9, Build profiles, and CANON K26).
- Naive galena (`refuse/src/main.gln`):
```galena
module top(bus: esc_f_bus.Axil, hb: bool at async(hb) { role: .heartbeat }, enc_a: bool at async(enc_a), enc_b: bool at async(enc_b), adc_miso: bool at async(adc_miso)) on sys {   // profile release (the default)
    inst ctl   = foc_current(bus: bus, hb: hb, enc_a: enc_a, enc_b: enc_b, adc_miso: adc_miso);
    inst plant = pmsm_plant(gates: ctl.gates, brake: ctl.brake);   // rig plant in a release module
}
```
- Expected: `G70201 rig_logic_in_release`, layer galena stage 7 (build profiles), emitter `galena`, at `src/main.gln:3:18`.
- Correct galena (`accept/src/main.gln`):
```galena
profile test_rig { module rig_top(bus: esc_f_bus.Axil, hb: bool at async(hb) { role: .heartbeat }, enc_a: bool at async(enc_a), enc_b: bool at async(enc_b), adc_miso: bool at async(adc_miso)) on sys { inst ctl = foc_current(bus: bus, hb: hb, enc_a: enc_a, enc_b: enc_b, adc_miso: adc_miso); inst plant = pmsm_plant(gates: ctl.gates, brake: ctl.brake); } }
```
- Why better: A release image hash that contains rig logic would ship a simulated plant inside a real drive; the profile is a manifest field, so the refusal is mechanical.
- Test stanza (`conformance/galena/G70201_rig_logic_in_release/expect.toml`):
```toml
schema = 1
code = "G70201"
slug = "rig_logic_in_release"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:3:18"
message_contains = ["pmsm_plant", "test_rig"]
witness = {}
[accept]
allow = []
```

### A12. `G70306 enable_field_missing`
- Bug class: A power-stage output with no proved off state (no `enable` field reset by the watchdog trip).
- Evidence: [A] stnolting/neorv32@7645363 (a disabled channel drove `'0'` regardless of polarity, so an active-low output was asserted while "disabled").
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: false);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: true);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Fixtures: the fabric fixture; cuprite board with gate nets `off: low`, the `hb` net pulled low, an MCU pin on the `hb` net (row 2 due), cuprite `esc_f` CU-B2 rows (`t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms), and `power_modes` `drive(f_pwm: 20kHz, align: .center)`; `refuse/carries/carries.toml` and `accept/carries/carries.toml` each hold `proofs = [{ id = "quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat", proves = "cuprite:esc_f.heartbeat", outcome = "proved" }]` (row 2's prover is not in the workspace, lithos 11.11); row 1's `proved_by` names the case's own galena unit (`galena:bridge`; `galena:loop1` in A13).
- Expected: `G70306 enable_field_missing`, layer galena stage 7 (safe-off, CANON K37), emitter `galena`, at `src/main.gln:6:113`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Why better: Duty 0 is not an off state; an `enable` that resets to `.disabled` and is returned there by the trip gives one proved off condition for reset, disable and heartbeat loss.
- Test stanza (`conformance/galena/G70306_enable_field_missing/expect.toml`):
```toml
schema = 1
code = "G70306"
slug = "enable_field_missing"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:6:113"
message_contains = ["enable", "reset_on", "wd.trip"]
witness = {}
[accept]
allow = []
```

### A13. `G70302 trip_reset_missing`
- Bug class: A wound-up integrator or stale duty applied on re-enable after a heartbeat trip.
- Evidence: (no mined commit; rule from 6.11.1.5 and CANON K37).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module loop1(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    model { state integ: fixed<i20, frac: 12> = 0 sat(-4.0, 4.0); action step when pwm.valley and regs.enable == .enabled and not wd.trip { } }   // ..; no reset_on wd.trip, no hold
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: integ.to(fixed<u16, frac: 16>, .sat, .trunc), kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Fixtures: as `G70306 enable_field_missing` (A12).
- Expected: `G70302 trip_reset_missing`, layer galena stage 7 (safe-off, trip reset cone), emitter `galena`, at `src/main.gln:7:13`; the refuse run also emits `G70303 state_runs_while_off` for `integ` (allowed), and the accept source applies both fix-its (`reset_on` for `G70302 trip_reset_missing`, the `hold` action for `G70303 state_runs_while_off`).
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module loop1(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    model { state integ: fixed<i20, frac: 12> = 0 reset_on [wd.trip] sat(-4.0, 4.0); action hold when wd.trip or regs.enable != .enabled { integ = 0.0; } action step when pwm.valley and regs.enable == .enabled and not wd.trip { } }   // ..
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: integ.to(fixed<u16, frac: 16>, .sat, .trunc), kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Why better: After a trip the integrator keeps its pre-trip value, which the first post-enable period applies; resetting every register in the duty cone on the trip, and holding every cone `state` at its reset value while the bridge is off (`G70303 state_runs_while_off`), makes this card's first post-enable duty a fresh one (what neither code checks: 6.11.1.5).
- Test stanza (`conformance/galena/G70302_trip_reset_missing/expect.toml`):
```toml
schema = 1
code = "G70302"
slug = "trip_reset_missing"
emitter = "galena"
stage = 7
also_allow = ["G70303"]
[[refuse]]
at = "src/main.gln:7:13"
message_contains = ["integ", "wd.trip", "reset_on"]
witness = {}
[accept]
allow = []
```

### A14. `G90107 freq_band_unknown`
- Bug class: Reading `d.freq` of a domain whose frequency band cannot be derived.
- Evidence: (no mined commit; rule from 6.7, Oscillator facts and Domain frequency and events).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric { clocks: { sys: { from: board.osc, buffer: .global } }, reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } }, target: lattice.ecp5@0 }
module div() on sys { let n = (1 / 115200Hz).cycles_in(sys, .down); }
```
- Fixtures: `refuse/carries/cuprite_esc_f_r1_board_netlist.json` whose clock-role net `osc` has no frequency band; `accept/carries/` holds the same carry with `osc` at `100MHz +/- 50ppm` (the source is unchanged: the band is the board fact, never authored in galena).
- Expected: `G90107 freq_band_unknown`, layer galena stage 9 (target kit, domain frequency), emitter `galena`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric { clocks: { sys: { from: board.osc, buffer: .global } }, reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } }, target: lattice.ecp5@0 }
module div() on sys { let n = (1 / 115200Hz).cycles_in(sys, .down); }   // the accept board_netlist gives osc the band 100MHz +/- 50ppm
```
- Why better: Dividers and dead-time cycle counts derive from a frequency band; with no band there is no conservative rounding to do, so the build stops.
- Test stanza (`conformance/galena/G90107_freq_band_unknown/expect.toml`):
```toml
schema = 1
code = "G90107"
slug = "freq_band_unknown"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:2:20"
message_contains = ["sys", "freq"]
witness = {}
[accept]
allow = []
```

### A15. `C53701 current_sampled_early`
- Bug class: A duty clamp that leaves the low-side ADC window shorter than the sense chain needs.
- Evidence: (no mined commit; rule from 6.11.1.2, 6.11.3 step 4, and CANON K2).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 46 replaced by:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.95 commit at pwm.valley reset_on wd.trip;   // authored range 0..=0.95
```
- Fixtures: cuprite `esc_f` rows: `require duty_max <= board.i_a.duty_max_allowed proved_by galena:foc_current`, `t_valid.hi` 2.26 us; `board.i_a.t_sample` 0.5 us.
- Expected: `C53701 current_sampled_early`, layer galena stage 7, prover of the CANON K2 row (RTL PWM), emitter `galena`, at `src/main.gln:46:44`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 46 is:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 commit at pwm.valley reset_on wd.trip;   // authored range: the K2 clamp (6.11.3 step 4)
```
- Why better: The clamp that firmware or fabric enforces is checked against the board's settling numbers, so a duty range that blinds the current sensor is refused before it is measured as noise.
- Test stanza (`conformance/galena/C53701_current_sampled_early/expect.toml`):
```toml
schema = 1
code = "C53701"
slug = "current_sampled_early"
emitter = "galena"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:46:44"
message_contains = ["duty_lim", "window"]
witness = { window = "1.136us", needed = "2.76us" }
[accept]
allow = []
```

### A16. `C53703 dead_time_short`
- Bug class: Fabric dead time shorter than the gate driver and FET corners require (brake chopper included).
- Evidence: [A] odriverobotics/ODrive@1734f86 and @f3a484d (brake-resistor dead-time violation check and a polarity bug on the chopper leg).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 100 replaced by:
```galena
        inst br_b = std.half_bridge#(carrier: pwm, dead_time: 20ns, off_level: .low)(duty: regs.brake_duty, kill: wd.trip, enable: regs.enable == .enabled);
```
- Fixtures: cuprite row `cuprite:esc_f.brake_a.dead_time` with `bounds` and `board.drv_b.driver_config` (`DriverConfig@1`).
- Expected: `C53703 dead_time_short`, layer galena stage 7, prover of the CANON K6b row (RTL PWM), emitter `galena`, at `src/main.gln:100:52`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 100 is:
```galena
        inst br_b = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.brake_duty, kill: wd.trip, enable: regs.enable == .enabled);
```
- Why better: Each bridge, the chopper too, gets its own row with its own driver and FET corners, so the shoot-through margin is proved per leg instead of assumed from the main bridge.
- Test stanza (`conformance/galena/C53703_dead_time_short/expect.toml`):
```toml
schema = 1
code = "C53703"
slug = "dead_time_short"
emitter = "galena"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:100:52"
message_contains = ["brake_a", "t_dead_ctl"]
witness = { t_dead_ctl_lo = "26.9985ns" }
[accept]
allow = []
```

### A17. `C53807 panic_path_slow`
- Bug class: A heartbeat watchdog too slow to switch the bridge off within the board's bound.
- Evidence: (no mined commit; rule from 6.11.1.2, 6.11.1.4 and CANON K37).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 65 replaced by:
```galena
        inst wd   = std.heartbeat_watchdog#(t_wd: 900_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);   // 9 ms at 100 MHz
```
- Fixtures: cuprite `esc_f` CU-B2 rows: `t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms; both `carries.toml` hold the row-2 `proofs` record of A12.
- Expected: `C53807 panic_path_slow`, layer galena stage 7, prover of CU-B2 row 1 (CANON K37, RTL PWM), emitter `galena`, at `src/main.gln:65:45`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 65 is:
```galena
        inst wd   = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
```
- Why better: The three K37 inequalities are checked against the published trip-latency band, synchronizer and sampling quantum included, not against a hand estimate of `t_wd * period`.
- Test stanza (`conformance/galena/C53807_panic_path_slow/expect.toml`):
```toml
schema = 1
code = "C53807"
slug = "panic_path_slow"
emitter = "galena"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:65:45"
message_contains = ["t_bridge_off_max", "t_trip"]
witness = { lhs = "11.15048ms", bound = "8ms" }
[accept]
allow = []
```

### A18. `C53808 panic_path_unproved`
- Bug class: A fabric-only bridge controller that no `watchdog` line guards is released.
- Evidence: (no mined commit; rule from 6.11.1.2 and CANON K37).
- Naive galena (`refuse/src/main.gln`):
```galena
module bridge(bus: Apb3, gates: out bits<2>) on sys side controller {   // no `{ role: .heartbeat }` port: no counter
    impl { gates = 0b01; }                       // hand PWM, `gates` bound to no gate net
}
// lithos release esc_f
```
- Fixtures: cuprite board with no MCU pin on a heartbeat net (row 2 not due); the accept board has one (row 2 due); both carry the CU-B2 rows of A12 (row 2 in `accept/` only), and `accept/carries/carries.toml` holds the row-2 `proofs` record of A12, and in `refuse/` `gates` is bound to no gate net of the board (as A19's refuse), so 6.11's module check prints no `G70301 safe_off_unproved` there and the refuse run prints `C53808 panic_path_unproved` alone, galena recording `unproved: no_watchdog_line` for the unit row 1's `proved_by` names (`galena:bridge`).
- Expected: `C53808 panic_path_unproved`, layer kernel ledger join; galena records `unproved: no_watchdog_line`, emitter `kernel(ledger_join)`, at `src/main.gln:1:8`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
// lithos release esc_f
```
- Why better: A bridge with no independent liveness check cannot release in v0; the fabric-internal mechanism is a v0.5 cut, not a silent pass.
- Test stanza (`conformance/cuprite/C53808_panic_path_unproved__galena/expect.toml`):
```toml
schema = 1
code = "C53808"
slug = "panic_path_unproved"
emitter = "kernel(ledger_join)"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["no_watchdog_line", "hard_fault"]
witness = {}
[accept]
allow = []
```

### A19. `C53722 dead_time_unproved`
- Bug class: A bridge driven from fabric whose dead-time row has no proof.
- Evidence: (no mined commit; rule from 6.11.1.3 and CANON K6b).
- Naive galena (`refuse/src/main.gln`):
```galena
module bridge(gates: out bits<2>) on sys side controller {
    impl { gates = 0b01; }                       // hand PWM, no std.half_bridge: no dead_time proof
}
```
- Fixtures: refuse: the cuprite row `cuprite:esc_f.bridge_a.dead_time proved_by galena:bridge`; accept: that row, the `board.drv.driver_config` carry (`DriverConfig@1`) its `named_carries` lists, and the fixtures of `G70301 safe_off_unproved` (A12) with `gates` bound to a gate pair of `bridge_a`, which the fix's carrier, heartbeat port, gate binding and dead-time proof read.
- Expected: `C53722 dead_time_unproved`, layer kernel ledger join on the CANON K6b row, emitter `kernel(ledger_join)`, at `src/main.gln:1:8` (the module header: no field of the refuse workspace binds the row's gate nets).
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Why better: A row with no `proved` or `refuted(..)` proof is refused at the join, so a hand-written PWM cannot release past an unchecked dead time.
- Test stanza (`conformance/cuprite/C53722_dead_time_unproved__galena/expect.toml`):
```toml
schema = 1
code = "C53722"
slug = "dead_time_unproved"
emitter = "kernel(ledger_join)"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["dead_time", "bridge_a"]
witness = {}
[accept]
allow = []
```

### A20. `C53724 settle_window_unproved`
- Bug class: A window row on an RTL-PWM board with no galena proof (no `std.sampler`).
- Evidence: (no mined commit; rule from 6.11.1.2 and CANON K2).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module foc() on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(.., start: pwm.valley);   // no sampler: no settle_window proof
}
```
- Fixtures: cuprite row `require duty_max <= board.i_a.duty_max_allowed proved_by galena:foc_current`.
- Expected: `C53724 settle_window_unproved`, layer kernel ledger join on the CANON K2 row, emitter `kernel(ledger_join)`, at `src/main.gln:5:66`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
use cuprite:esc_f@r1.power_modes as modes;
module foc() on sys side controller {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst loop = std.sampler#(carrier: pwm, lead: 0s)(done: false);
    inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(.., start: loop.sample);
}
```
- Why better: The window is a proof obligation with a named prover; a missing proof is a refusal at the join, never an implicit pass.
- Test stanza (`conformance/cuprite/C53724_settle_window_unproved__galena/expect.toml`):
```toml
schema = 1
code = "C53724"
slug = "settle_window_unproved"
emitter = "kernel(ledger_join)"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:5:66"
message_contains = ["duty_max", "i_a"]
witness = {}
[accept]
allow = []
```

### A21. `T20202 commit_point_missing`
- Bug class: A PWM duty register applied mid-period (no commit event).
- Evidence: [A] lowRISC/opentitan@b2a422bb (a new duty could land mid-pulse; fixed by switching only at a legal boundary).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 46 replaced by:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 reset_on wd.trip;   // no commit at: read by the periodic duty: inputs of std.half_bridge
```
- Expected: `T20202 commit_point_missing`, layer galena stage 2 (commit holds, cross-product rule), emitter `galena`, at `src/main.gln:46:9`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 46 is:
```galena
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 commit at pwm.valley reset_on wd.trip;   // authored range: the K2 clamp (6.11.3 step 4)
```
- Why better: The commit event is a declared fact of the field, so the holding register and its crossing are derived and the duty changes only at the valley.
- Test stanza (`conformance/galena/T20202_commit_point_missing/expect.toml`):
```toml
schema = 1
code = "T20202"
slug = "commit_point_missing"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:46:9"
message_contains = ["duty_lim", "commit at pwm.valley"]
witness = {}
[accept]
allow = []
```

### A23. `T50405 fidelity_requirement_unmet`
- Bug class: A test that needs dead time modelled, run against a plant that omits it.
- Evidence: (no mined commit; rule from 6.9, Fidelity inputs, and CANON K34).
- Naive galena (`refuse/src/main.gln`):
```galena
test dt_check for rig_top runs [bench(rig(ecp5_rig))] at fidelity covers [dead_time] { }   // ..; plant omits dead_time
```
- Expected: `T50405 fidelity_requirement_unmet`, layer galena fidelity derivation (CANON K34), emitter `galena`, at `src/main.gln:1:67`.
- Correct galena (`accept/src/main.gln`):
```galena
test dt_check for rig_top runs [bench(rig(ecp5_rig))] at fidelity covers [quantisation] { }   // ..; or a plant that models dead time
```
- Why better: The fidelity digest records what the run modelled, so a claim about dead time cannot be closed by a run that never simulated it.
- Test stanza (`conformance/galena/T50405_fidelity_requirement_unmet/expect.toml`):
```toml
schema = 1
code = "T50405"
slug = "fidelity_requirement_unmet"
emitter = "galena"
stage = 5
emitter_stage = 8
[[refuse]]
at = "src/main.gln:1:67"
message_contains = ["dead_time", "omits"]
witness = {}
[accept]
allow = []
```

### A24. `T50406 within_across_resampler`
- Bug class: A tolerance refinement claimed across a cosim resampler.
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R4).
- Naive galena (`refuse/src/main.gln`):
```galena
impl refines model within(q_eps) map { i_d = cosim.resample(acc_d).si() } { }   // ..; compared across the resampler
```
- Expected: `T50406 within_across_resampler`, layer galena relation check (6.4 rule R4), emitter `galena`, at `src/main.gln:1:20`.
- Correct galena (`accept/src/main.gln`):
```galena
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..; compare at impl steps
```
- Why better: An eps measured through a resampler bounds the resampler, not the implementation.
- Test stanza (`conformance/galena/T50406_within_across_resampler/expect.toml`):
```toml
schema = 1
code = "T50406"
slug = "within_across_resampler"
emitter = "galena"
stage = 5
emitter_stage = 3
[[refuse]]
at = "src/main.gln:1:20"
message_contains = ["resampler"]
witness = {}
[accept]
allow = []
```

### A25. `G70101 refines_counterexample` (fixed point)
- Bug class: The implementation narrows a mapped fixed-point value other than its model does, so the two disagree bit for bit.
- Evidence: (no mined commit; rule from 6.4, Relation row).
- Naive galena (`refuse/src/main.gln`):
```galena
impl refines model map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .trunc) } { }   // ..; test `b2b` runs it at `twin(impl)`; the model's `step` narrows `integ_q` with `.round_half_even`
```
- Expected: `G70101 refines_counterexample`, layer galena stage 7 (refinement), emitter `galena`, at `src/main.gln:1:1`.
- Correct galena (`accept/src/main.gln`):
```galena
impl refines model map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .round_half_even) } { }   // ..; the map narrows as the model's `step` does
```
- Why better: Fixed-point values at mapped points must match exactly; a mismatch is a real disagreement, not tolerance noise.
- Test stanza (`conformance/galena/G70101_refines_counterexample__fixed_point/expect.toml`):
```toml
schema = 1
code = "G70101"
slug = "refines_counterexample"
verb = "test"
args = ["--level", "twin(impl)", "--seed", "0x1d2c"]
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:1:1"
message_contains = ["foc_current", "b2b"]
witness = {}
[accept]
allow = []
```

### A26. `T50805 lowering_field_missing`
- Bug class: A backend run with an incomplete lowering manifest.
- Evidence: (no mined commit; rule from 6.9, Backend semantic profile).
- Naive galena (`refuse/src/main.gln`):
```galena
// refuse/carries/foc_current_sim_manifest.json: LoweringManifest@1 { profile: galena, states: 2, delays: ignored }   (x_initial, comb_eval, engine_hash absent)
```
- Expected: `T50805 lowering_field_missing`, layer galena run manifest (`LoweringManifest@1`), emitter `galena`, at `src/main.gln:1:50`.
- Correct galena (`accept/src/main.gln`):
```galena
// LoweringManifest@1 { profile: galena, states: 2, x_assign, x_initial: random(seed), delays: ignored, specify: ignored, comb_eval: synthesis, engine_hash }
```
- Why better: A result whose semantics are not recorded cannot be compared or re-run; the manifest makes the backend's assumptions part of the evidence.
- Test stanza (`conformance/galena/T50805_lowering_field_missing/expect.toml`):
```toml
schema = 1
code = "T50805"
slug = "lowering_field_missing"
emitter = "galena"
stage = 5
emitter_stage = 8
[[refuse]]
at = "src/main.gln:1:50"
message_contains = ["x_initial", "LoweringManifest@1"]
witness = {}
[accept]
allow = []
```

### A27. `R26320 relation_direction`
- Bug class: A controller-side module that claims `encloses` (a plant-side relation).
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R6, and CANON K34).
- Naive galena (`refuse/src/main.gln`):
```galena
module foc_current() on sys side controller {
    impl encloses model within(derived) { }   // ..
}
```
- Expected: `R26320 relation_direction`, layer relation check (CANON K34, side typing), emitter `kernel(relation_check)`, at `src/main.gln:2:10`.
- Correct galena (`accept/src/main.gln`):
```galena
module foc_current() on sys side controller {
    impl refines model within(derived) map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .trunc) } { }   // ..
}
```
- Why better: A controller is checked as refining its model and a plant solver as enclosing its dynamics; mixing them inverts the soundness direction.
- Test stanza (`conformance/lithos/R26320_relation_direction/expect.toml`):
```toml
schema = 1
code = "R26320"
slug = "relation_direction"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 3
[[refuse]]
at = "src/main.gln:2:10"
message_contains = ["side controller", "refines"]
witness = {}
[accept]
allow = []
```

### A28. `R26324 eps_unaccounted`
- Bug class: A tolerance with no unmodelled terms behind it.
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R2).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled q_eps { }
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..
```
- Expected: `R26324 eps_unaccounted`, layer relation check (6.4 rule R2), emitter `kernel(relation_check)`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = derived source("fixed<i15, frac: 12> lsb of acc_d") retire: proof }
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..
```
- Why better: Every tolerance is a list of named, sourced, retirable terms; an empty eps would be an unexplained number.
- Test stanza (`conformance/lithos/R26324_eps_unaccounted/expect.toml`):
```toml
schema = 1
code = "R26324"
slug = "eps_unaccounted"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 3
[[refuse]]
at = "src/main.gln:2:20"
message_contains = ["q_eps", "term"]
witness = {}
[accept]
allow = []
```

### A29. `R26327 widening_unretirable`
- Bug class: A hand-authored term that claims `retire: closed(derived)`, a level only the plant-solver lowering can derive.
- Evidence: (no mined commit; rule from 6.4, Terms the lowering adds, and CANON K9, K10, K34).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled sw_eps { intra: dyn on i_abc = band(0..=ts * slew.wc) source("step boundary") retire: closed(derived) }   // authored by hand
```
- Expected: `R26327 widening_unretirable`, layer term retire check (CANON K9, K10), emitter `kernel(relation_check)`, at `src/main.gln:1:98`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled sw_eps { intra: dyn on i_abc = band(0..=ts * slew.wc) source("step boundary") retire: bench(dyno_article) }
```
- Why better: `closed(derived)` is reserved for the term the lowering derives itself; an authored term must name a retire level some run can reach, or it would sit in the debt forever.
- Test stanza (`conformance/lithos/R26327_widening_unretirable/expect.toml`):
```toml
schema = 1
code = "R26327"
slug = "widening_unretirable"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:98"
message_contains = ["retire", "intra", "closed(derived)"]
witness = {}
[accept]
allow = []
```

### A30. `R26328 widening_zero`
- Bug class: A hand-authored zero-width term passed off as exact.
- Evidence: (no mined commit; rule from 6.4, Terms the lowering adds, and CANON K9).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = band(0..=0) source("no rounding") retire: proof }
```
- Expected: `R26328 widening_zero`, layer term band check (CANON K9 exact rule), emitter `kernel(relation_check)`, at `src/main.gln:1:46`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = exact source(proof(q_round_bound)) retire: proof }   // zero width only through a Proof@1
```
- Why better: Zero width is legal only when a proof derives it; an authored zero is the classic optimistic error band.
- Test stanza (`conformance/lithos/R26328_widening_zero/expect.toml`):
```toml
schema = 1
code = "R26328"
slug = "widening_zero"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:46"
message_contains = ["q_round", "zero"]
witness = {}
[accept]
allow = []
```

### A31. `R26329 structure_change_in_fit_chain`
- Bug class: A new plant mode set read under an old `#fit` chain.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, and CANON K1, K7).
- Naive galena (`refuse/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_a#fit=3) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)   // fit 3 adds the chopper modes
```
- Fixtures: `Fit@1` generation 3 of `cuprite:esc_f.drive_a.fit` with a mode set that differs from generation 2.
- Expected: `R26329 structure_change_in_fit_chain`, layer fit chain check (CANON K1, K7), emitter `kernel(ledger_join)`, at `src/main.gln:1:34`.
- Correct galena (`accept/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_brake#fit=1) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)   // new structure = new subject
```
- Why better: A fit can tighten numbers inside a fixed structure; a structural change is a new plant, so old evidence cannot silently carry over.
- Test stanza (`conformance/lithos/R26329_structure_change_in_fit_chain/expect.toml`):
```toml
schema = 1
code = "R26329"
slug = "structure_change_in_fit_chain"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:34"
message_contains = ["mode set", "subject"]
witness = {}
[accept]
allow = []
```

### A32. `R26332 fit_unpinned`
- Bug class: A plant lowering that reads whatever fit is current.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, and CANON K7).
- Naive galena (`refuse/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_a) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
```
- Expected: `R26332 fit_unpinned`, layer carry read check (CANON K7), emitter `kernel(carry_io)`, at `src/main.gln:1:13`.
- Correct galena (`accept/src/main.gln`):
```galena
lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
```
- Why better: A rig built against an unpinned fit changes when someone re-identifies the motor; pinning makes the change one reviewed line.
- Test stanza (`conformance/lithos/R26332_fit_unpinned/expect.toml`):
```toml
schema = 1
code = "R26332"
slug = "fit_unpinned"
emitter = "kernel(carry_io)"
stage = 2
emitter_stage = 1
[[refuse]]
at = "src/main.gln:1:13"
message_contains = ["#fit"]
witness = {}
[accept]
allow = []
```

### A33. `R26205 carry_cycle`
- Bug class: A galena register carry computed from a carry that depends on it.
- Evidence: (no mined commit; rule from 6.10 and CANON K36).
- Naive galena (`refuse/src/main.gln`):
```galena
carry t_after_valley: Register computed_from [cuprite:esc_f.i_a.duty_max_allowed] = 1.5us;   // duty_max_allowed lists board.t_after_valley
```
- Expected: `R26205 carry_cycle`, layer kernel carry graph (CANON K36), emitter `kernel(ledger_join)`, at `src/main.gln:1:32`.
- Correct galena (`accept/src/main.gln`):
```galena
carry t_after_valley: Register computed_from [] = 1.5us;   // the sampler offset is an authored literal
```
- Why better: A cycle in `computed_from` makes staleness undecidable; the graph is checked once, at publish.
- Test stanza (`conformance/lithos/R26205_carry_cycle__galena/expect.toml`):
```toml
schema = 1
code = "R26205"
slug = "carry_cycle"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:32"
message_contains = ["cycle", "t_after_valley"]
witness = {}
[accept]
allow = []
```

### A34. `R26337 computed_from_missing`
- Bug class: A galena v carry published without its `computed_from` field.
- Evidence: (no mined commit; rule from 6.10 and CANON K36).
- Naive galena (`refuse/src/main.gln`):
```galena
carry regmap = regs.schema();   // published by a producer that omits computed_from
```
- Expected: `R26337 computed_from_missing`, layer kernel carry envelope (CANON K36), emitter `kernel(ledger_join)`, at `src/main.gln:1:1`.
- Correct galena (`accept/src/main.gln`):
```galena
carry regmap = regs.schema();   // producer attests computed_from: [] (authored literals, CANON K36)
```
- Why better: Every v carry says what it was computed from, so a downstream proof knows when it went stale.
- Test stanza (`conformance/lithos/R26337_computed_from_missing__galena/expect.toml`):
```toml
schema = 1
code = "R26337"
slug = "computed_from_missing"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:1"
message_contains = ["computed_from", "regmap"]
witness = {}
[accept]
allow = []
```

### A35. `R26310 proof_stale` (withdrawn)
- Withdrawn (decision N14-L46): every `check` re-derives every proof, so `R26310 proof_stale` marks a prover that read an input it did not record, a tool defect; its only case is the kernel `defect` case `conformance/lithos/R26310_proof_stale/` (lithos 11.11). Galena 6.13 keeps the row as a kernel citation. The id A35 is not reused.

### A36. `R26204 proof_hand_written`
- Bug class: A galena proof carry written into the tree by hand (outside the run cache, which every `lithos check` rebuilds).
- Evidence: (no mined commit; rule from 6.10 and CANON K33).
- Naive galena (`refuse/src/main.gln`):
```galena
// refuse/derived/galena/foc_current.proof.dead_time.lart written by hand: a Proof@1 file in the tree, outcome proved
```
- Expected: `R26204 proof_hand_written`, layer kernel re-derivation (CANON K33), emitter `kernel(ledger_join)`, at `src/main.gln:1:4`.
- Correct galena (`accept/src/main.gln`):
```galena
// no proof file in the tree: lithos check writes the proof to the run cache
```
- Why better: every `check` re-derives every proof; a file that only claims `proved` is refused.
- Test stanza (`conformance/lithos/R26204_proof_hand_written__galena/expect.toml`):
```toml
schema = 1
code = "R26204"
slug = "proof_hand_written"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:4"
message_contains = ["proof", "lithos check"]
witness = {}
[accept]
allow = []
```

### A37. `R26336 premise_reason_unchecked`
- Bug class: A `retire: premise(..)` whose reason is outside the CANON K10 list.
- Evidence: (no mined commit; rule from lithos 4.6 and CANON K10).
- Naive galena (`refuse/src/main.gln`):
```galena
// a test term on the rig excitation stimuli of the current loop declares retire: premise(too_risky): a name outside the CANON K10 list (a quoted string is refused at parse, R10201 syntax_unexpected)
```
- Expected: `R26336 premise_reason_unchecked`, layer kernel premise check (CANON K10), emitter `kernel(relation_check)`, at `src/main.gln:1:83`.
- Correct galena (`accept/src/main.gln`):
```galena
// the premise names a CANON K10 reason whose kernel check passes
```
- Why better: A premise reason is admitted only when the kernel can check it; free text is not evidence.
- Test stanza (`conformance/lithos/R26336_premise_reason_unchecked__galena/expect.toml`):
```toml
schema = 1
code = "R26336"
slug = "premise_reason_unchecked"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:83"
message_contains = ["premise", "reason"]
witness = {}
[accept]
allow = []
```

### A38. `R20201 name_unresolved`
- Bug class: Reading a name that is declared nowhere in scope (a typo of a port name).
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module pass(x: u8, q: out u8) on sys {
    q = x_in;                                 // x_in is declared nowhere
}
```
- Expected: `R20201 name_unresolved`, layer kernel stage 2 (names; galena has no code of its own), emitter `kernel(names)`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module pass(x: u8, q: out u8) on sys {
    q = x;
}
```
- Why better: Names resolve before any kind or width check, so a typo is reported as the typo, not as a cascade of width and domain errors on an unknown node.
- Test stanza (`conformance/lithos/R20201_name_unresolved__galena/expect.toml`):
```toml
schema = 1
code = "R20201"
slug = "name_unresolved"
emitter = "kernel(names)"
stage = 2
[[refuse]]
at = "src/main.gln:2:9"
message_contains = ["x_in"]
witness = {}
[accept]
allow = []
```

### A39. `G20102 missing_width_kind`
- Bug class: A width-bearing parameter with no width kind, leaving the zero-width case undefined.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module any_set#(w where w in 1..=64)(x: bits<w>, q: out bool) on sys {
    q = x.any(empty: false);
}
```
- Expected: `G20102 missing_width_kind`, layer galena stage 2 (kinds), emitter `galena`, at `src/main.gln:1:17`.
- Correct galena (`accept/src/main.gln`):
```galena
module any_set#(w: pos where w in 1..=64)(x: bits<w>, q: out bool) on sys {
    q = x.any(empty: false);
}
```
- Why better: `pos` or `nat` says whether zero is a legal width; with no default the author decides once whether the empty bus exists, instead of finding out at the instance that hits it.
- Test stanza (`conformance/galena/G20102_missing_width_kind/expect.toml`):
```toml
schema = 1
code = "G20102"
slug = "missing_width_kind"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:17"
message_contains = ["w", "pos", "nat"]
witness = {}
[accept]
allow = []
```

### A40. `G20301 param_domain_unbounded`
- Bug class: A parameter used in a width with no finite domain, so the body is never checked at its corners.
- Evidence: (no mined commit; rule from 6.2, Parameter domains)
- Naive galena (`refuse/src/main.gln`):
```galena
module lane_select#(n: pos)(sel: int<0..=n - 1>, lanes: [n]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Expected: `G20301 param_domain_unbounded`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:21`.
- Correct galena (`accept/src/main.gln`):
```galena
module lane_select#(n: pos where n in 1..=64)(sel: int<0..=n - 1>, lanes: [n]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Why better: A finite `where` domain lets the compiler check the body for every value at definition time (n == 1 included), not only at the instances that happen to exist.
- Test stanza (`conformance/galena/G20301_param_domain_unbounded/expect.toml`):
```toml
schema = 1
code = "G20301"
slug = "param_domain_unbounded"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:21"
message_contains = ["n", "where"]
witness = {}
[accept]
allow = []
```

### A41. `G22105 width_for_param`
- Bug class: A width expression that is unrepresentable for one value of its parameter domain.
- Evidence: (no mined commit; rule from 6.2, Parameter domains)
- Naive galena (`refuse/src/main.gln`):
```galena
module low_half#(w: pos where w in 1..=32)(x: i<w>, q: out i<w - 1>) on sys {
    q = x.shr(1).to(i<w - 1>, .sat);
}
```
- Expected: `G22105 width_for_param`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:60`.
- Correct galena (`accept/src/main.gln`):
```galena
module low_half#(w: pos where w in 2..=32)(x: i<w>, q: out i<w - 1>) on sys {
    q = x.shr(1).to(i<w - 1>, .sat);
}
```
- Why better: `i<0>` does not exist; the domain check names the value (`w = 1`) at which the port type breaks, so the corner is fixed in the declaration instead of discovered by the first user who instantiates it.
- Test stanza (`conformance/galena/G22105_width_for_param/expect.toml`):
```toml
schema = 1
code = "G22105"
slug = "width_for_param"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:60"
message_contains = ["i<w - 1>", "w = 1"]
witness = { w = "1" }
[accept]
allow = []
```

### A42. `G20401 model_type_in_impl`
- Bug class: A model-only type (an abstract bounded list) used in synthesizable logic.
- Evidence: (no mined commit; rule from 6.4, Model types)
- Naive galena (`refuse/src/main.gln`):
```galena
module hist(x: u8, q: out u8) on sys {
    impl { state last: list<u8, 4> = []; q = x; }
}
```
- Expected: `G20401 model_type_in_impl`, layer galena stage 2 (model types), emitter `galena`, at `src/main.gln:2:24`.
- Correct galena (`accept/src/main.gln`):
```galena
module hist(x: u8, q: out u8) on sys {
    impl { state last: [4]u8 = [0, 0, 0, 0]; q = x; }
}
```
- Why better: A `list` has no fixed hardware shape; the impl writes the array it means, so the register count is visible in the source and the build report.
- Test stanza (`conformance/galena/G20401_model_type_in_impl/expect.toml`):
```toml
schema = 1
code = "G20401"
slug = "model_type_in_impl"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:24"
message_contains = ["list<u8, 4>", "impl"]
witness = {}
[accept]
allow = []
```

### A43. `G20402 assume_in_impl`
- Bug class: An `assume` written inside logic, letting the design vouch for its own environment.
- Evidence: (no mined commit; rule from 6.5, Immediate checks in logic)
- Naive galena (`refuse/src/main.gln`):
```galena
module lim(x: u8, q: out u8) on sys {
    assume x < 200;                           // an assumption inside logic
    q = x;
}
```
- Expected: `G20402 assume_in_impl`, layer galena stage 2 (properties), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module lim(x: u8, q: out u8) on sys {
    assert x < 200;                           // an immediate check: simulation and formal evaluate it
    q = x;
}
```
- Why better: An assumption belongs to a property block, where it becomes an obligation on whoever drives the input; inside logic it would silently narrow every proof of the module.
- Test stanza (`conformance/galena/G20402_assume_in_impl/expect.toml`):
```toml
schema = 1
code = "G20402"
slug = "assume_in_impl"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:5"
message_contains = ["assume", "property"]
witness = {}
[accept]
allow = []
```

### A44. `G22101 width_overflow`
- Bug class: An 8-bit sum assigned to an 8-bit result, dropping the carry silently.
- Evidence: (no mined commit; rule from 6.2, No width inference)
- Naive galena (`refuse/src/main.gln`):
```galena
module add8(a: u8, b: u8, sum: out u8) on sys {
    sum = a + b;                              // u<9> into u8
}
```
- Expected: `G22101 width_overflow`, layer galena stage 2 (widths), emitter `galena`, at `src/main.gln:2:11`.
- Correct galena (`accept/src/main.gln`):
```galena
module add8(a: u8, b: u8, sum: out u8) on sys {
    sum = (a + b).to(u8, .sat);
}
```
- Why better: Operators widen and only a named call narrows, so the overflow behaviour (wrap, saturate, check) is a written choice at the one place it happens.
- Test stanza (`conformance/galena/G22101_width_overflow/expect.toml`):
```toml
schema = 1
code = "G22101"
slug = "width_overflow"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:11"
message_contains = ["u<9>", "u8", ".to("]
witness = {}
[accept]
allow = []
```

### A45. `G22102 sign_mismatch`
- Bug class: Multiplying an unsigned by a signed operand, where the result signedness is a guess.
- Evidence: (no mined commit; rule from 6.2, No width inference)
- Naive galena (`refuse/src/main.gln`):
```galena
module mul(a: u8, s: i8, p: out i<17>) on sys {
    p = a * s;                                // u8 * i8
}
```
- Expected: `G22102 sign_mismatch`, layer galena stage 2 (widths), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module mul(a: u8, s: i8, p: out i<17>) on sys {
    p = a.to_signed() * s;                    // i<9> * i<8> = i<17>
}
```
- Why better: Mixed signedness is the classic Verilog sign-extension bug; `.to_signed()` makes the conversion value-preserving and visible.
- Test stanza (`conformance/galena/G22102_sign_mismatch/expect.toml`):
```toml
schema = 1
code = "G22102"
slug = "sign_mismatch"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:9"
message_contains = ["a", "s", "to_signed"]
witness = {}
[accept]
allow = []
```

### A46. `G22103 literal_into_encoding`
- Bug class: A plain literal stored into a Gray-coded register, bypassing the encoding.
- Evidence: (no mined commit; rule from 6.2, Polarity, encoding, validity)
- Naive galena (`refuse/src/main.gln`):
```galena
module gcount(q: out gray<4>) on sys {
    state g: gray<4> = 0;                     // literal into an encoded type
    g = g.next();
    q = g;
}
```
- Expected: `G22103 literal_into_encoding`, layer galena stage 2 (encodings), emitter `galena`, at `src/main.gln:2:24`.
- Correct galena (`accept/src/main.gln`):
```galena
module gcount(q: out gray<4>) on sys {
    state g: gray<4> = gray.encode(0);
    g = g.next();
    q = g;
}
```
- Why better: An encoded value has no literal constructor, so a register that only steps changes one bit per cycle by construction and a raw code never enters it.
- Test stanza (`conformance/galena/G22103_literal_into_encoding/expect.toml`):
```toml
schema = 1
code = "G22103"
slug = "literal_into_encoding"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:24"
message_contains = ["gray<4>", "gray.encode"]
witness = {}
[accept]
allow = []
```

### A47. `G22106 index_range_mismatch`
- Bug class: A 3-bit select into a 6-element array, leaving two select values with no defined result.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module pick(sel: u3, lanes: [6]u8, q: out u8) on sys {
    q = lanes[sel];                           // u3 has 8 values, the array 6
}
```
- Expected: `G22106 index_range_mismatch`, layer galena stage 2 (arrays), emitter `galena`, at `src/main.gln:2:15`.
- Correct galena (`accept/src/main.gln`):
```galena
module pick(sel: int<0..=5>, lanes: [6]u8, q: out u8) on sys {
    q = lanes[sel];
}
```
- Why better: An index type that covers exactly the array length leaves no out-of-range select to define, so no tool picks a silent default.
- Test stanza (`conformance/galena/G22106_index_range_mismatch/expect.toml`):
```toml
schema = 1
code = "G22106"
slug = "index_range_mismatch"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:15"
message_contains = ["sel", "6"]
witness = {}
[accept]
allow = []
```

### A48. `G22107 bool_compared`
- Bug class: Comparing a `bool` against a literal, the double-negation trap of active-low code.
- Evidence: (no mined commit; rule from 6.2, Types)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys {
    q = a == false;
}
```
- Expected: `G22107 bool_compared`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys {
    q = not a;
}
```
- Why better: `true` always means asserted, so `a` or `not a` is the whole vocabulary and a comparison against a literal cannot hide an inverted polarity.
- Test stanza (`conformance/galena/G22107_bool_compared/expect.toml`):
```toml
schema = 1
code = "G22107"
slug = "bool_compared"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:2:9"
message_contains = ["==", "not a"]
witness = {}
[accept]
allow = []
```

### A49. `G22201 stage_mismatch`
- Bug class: A pipe expression mixing a stage-1 value with a stage-0 input.
- Evidence: (no mined commit; rule from 6.6)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    y.data @ 2 = p @ 1 + c.data @ 0;          // operands at stages 1 and 0
}
```
- Expected: `G22201 stage_mismatch`, layer galena stage 2 (pipes), emitter `galena`, at `src/main.gln:3:26`.
- Correct galena (`accept/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;                  // carried to stage 1 beside p
    y.data @ 2 = p @ 1 + c1 @ 1;
}
```
- Why better: The stage index makes the retiming bug (an operand one register late) a type error at the expression, not a wrong sample on the bench.
- Test stanza (`conformance/galena/G22201_stage_mismatch/expect.toml`):
```toml
schema = 1
code = "G22201"
slug = "stage_mismatch"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:3:26"
message_contains = ["c.data", "stage"]
witness = {}
[accept]
allow = []
```

### A50. `G22202 latency_mismatch`
- Bug class: A pipe whose declared latency differs from the stage its output is written at.
- Evidence: (no mined commit; rule from 6.6)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 2 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;                       // output at stage 3
}
```
- Expected: `G22202 latency_mismatch`, layer galena stage 2 (pipes), emitter `galena`, at `src/main.gln:1:87`.
- Correct galena (`accept/src/main.gln`):
```galena
module mac(a: Stream<u16>, b: Stream<u16>, c: Stream<u32>, y: out Stream<u33>) on sys latency 3 ii 1 {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;
}
```
- Why better: The latency every consumer reads is the derived one; a stale declared number is refused instead of propagating into its consumers.
- Test stanza (`conformance/galena/G22202_latency_mismatch/expect.toml`):
```toml
schema = 1
code = "G22202"
slug = "latency_mismatch"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:87"
message_contains = ["latency", "2", "3"]
witness = { declared = "2", derived = "3" }
[accept]
allow = []
```

### A51. `G30101 domain_crossing`
- Bug class: A control signal from one clock domain used directly as a path condition in another.
- Evidence: (no mined commit; rule from 6.2, Domains are types, and 6.7)
- Naive galena (`refuse/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on sys {
    state r: u8 = 0;
    if go { r = 1; }                          // path condition at cap, block on sys
    q = r;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30101 domain_crossing`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:3:8`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctl(go: bool at cap, q: out u8) on sys {
    state r: u8 = 0;
    let go_s = ff_sync#(stages: 2, dst: sys)(go, init: false, reset: dst);
    if go_s { r = 1; }
    q = r;
}
```
- Why better: Every node carries its domain, path conditions included, so the unsynchronized control path that lints miss one expression shape at a time is one rule.
- Test stanza (`conformance/galena/G30101_domain_crossing/expect.toml`):
```toml
schema = 1
code = "G30101"
slug = "domain_crossing"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:3:8"
message_contains = ["go", "cap", "sys"]
witness = {}
[accept]
allow = []
```

### A52. `G30112 reset_entry_count`
- Bug class: A clock domain with two reset entries, so its registers have no single reset.
- Evidence: (no mined commit; rule from 6.2, Domains are types, Domain binding row)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles },
             aux_rst: { from: board.btn_rst, sync: sys, stretch: 64cycles } },   // second reset for sys
    target: lattice.ecp5@0,
}
```
- Expected: `G30112 reset_entry_count`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:5:14`. (Split from `G30102 reset_domain_crossing`, decision GA-66; the card was A52 of that code.)
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: A domain is the pair (clock, reset); one reset entry per clock makes the reset every `state` returns to unambiguous.
- Test stanza (`conformance/galena/G30112_reset_entry_count/expect.toml`):
```toml
schema = 1
code = "G30112"
slug = "reset_entry_count"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:5:14"
message_contains = ["sys", "aux_rst", "sys_rst"]
witness = {}
[accept]
allow = []
```

### A53. `G30103 protocol_split_crossing`
- Bug class: Synchronizing the valid bit of a stream alone, so data and valid arrive on different cycles.
- Evidence: (no mined commit; rule from 6.5, Crossing as a unit)
- Naive galena (`refuse/src/main.gln`):
```galena
module rx_flag(src: Stream<u8> at cap, v: out bool) on sys {
    v = ff_sync#(stages: 2, dst: sys)(src.fwd.valid, init: false, reset: dst);   // one face field crosses alone
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30103 protocol_split_crossing`, layer galena stage 3 (protocol crossings), emitter `galena`, at `src/main.gln:2:39`.
- Correct galena (`accept/src/main.gln`):
```galena
module rx_flag(src: Stream<u8> at cap, v: out bool) on sys {
    let q = async_fifo#(T: u8, depth: 16, stages: 2, dst: sys)(src, reset: write_side);   // the transfer crosses whole
    v = q.valid;
}
```
- Why better: A proto crosses only through a primitive that carries the whole transfer, so the transaction its rules describe still exists on the other side.
- Test stanza (`conformance/galena/G30103_protocol_split_crossing/expect.toml`):
```toml
schema = 1
code = "G30103"
slug = "protocol_split_crossing"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:39"
message_contains = ["src", "async_fifo", "handshake"]
witness = {}
[accept]
allow = []
```

### A54. `G30104 wave_two_domains`
- Bug class: One wave literal whose lanes name signals of two clock domains.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
module echo(a: bool at cap, q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
test echo_t for echo runs [sim] {
    wave seen = "a _/~~~~ ; q ___/~~";        // a at cap, q at sys
    drive a: seq(false, true);
    expect follows: q.wave matches seen;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30104 wave_two_domains`, layer galena stage 3 (waves), emitter `galena`, at `src/main.gln:5:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module echo(a: bool at cap, q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
test echo_t for echo runs [sim] {
    wave seen = "q ___/~~";
    drive a: seq(false, true);
    expect follows: q.wave matches seen;
}
```
- Why better: One character is one cycle of one clock; a wave across two clocks has no cycle to count, so its comparison would depend on the simulator phase.
- Test stanza (`conformance/galena/G30104_wave_two_domains/expect.toml`):
```toml
schema = 1
code = "G30104"
slug = "wave_two_domains"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:5:5"
message_contains = ["seen", "cap", "sys"]
witness = {}
[accept]
allow = []
```

### A55. `G30105 property_two_domains`
- Bug class: A property that reads signals of two clock domains in one temporal step.
- Evidence: (no mined commit; rule from 6.5, Single-domain properties)
- Naive galena (`refuse/src/main.gln`):
```galena
module flags(a: bool at cap, b: bool, q: out bool) on sys {
    q = b;
    require no_glitch: always (a and b) implies q;   // a at cap, b and q at sys
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30105 property_two_domains`, layer galena stage 3 (properties), emitter `galena`, at `src/main.gln:3:13`.
- Correct galena (`accept/src/main.gln`):
```galena
module flags(a: bool at cap, b: bool, q: out bool) on sys {
    q = b;
    let a_s = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
    require no_glitch: always (a_s and b) implies q;
}
```
- Why better: Temporal operators count cycles of one domain; a property about a crossing is written over the synchronized side, where it has a meaning.
- Test stanza (`conformance/galena/G30105_property_two_domains/expect.toml`):
```toml
schema = 1
code = "G30105"
slug = "property_two_domains"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:3:13"
message_contains = ["no_glitch", "cap", "sys"]
witness = {}
[accept]
allow = []
```

### A56. `G30106 async_sources_combined`
- Bug class: Two asynchronous pins combined before synchronization, so the glitch of the OR is sampled.
- Evidence: (no mined commit; rule from 6.2, Domains are types, Async sources row)
- Naive galena (`refuse/src/main.gln`):
```galena
module enc_any(a: bool at async(enc_a), b: bool at async(enc_b), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a or b, init: false, reset: dst);   // combined, then synchronized
}
```
- Expected: `G30106 async_sources_combined`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:2:39`.
- Correct galena (`accept/src/main.gln`):
```galena
module enc_any(a: bool at async(enc_a), b: bool at async(enc_b), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst) or ff_sync#(stages: 2, dst: sys)(b, init: false, reset: dst);
}
```
- Why better: Each pin is its own asynchronous source; synchronizing each before combining keeps the combinational glitch out of the synchronizer input.
- Test stanza (`conformance/galena/G30106_async_sources_combined/expect.toml`):
```toml
schema = 1
code = "G30106"
slug = "async_sources_combined"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:39"
message_contains = ["enc_a", "enc_b"]
witness = {}
[accept]
allow = []
```

### A57. `G30107 reset_group_root_mismatch`
- Bug class: A reset group whose members come from two unrelated reset sources.
- Evidence: (no mined commit; rule from 6.2, Reset group row, and 6.7)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: power_on, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }      // roots board.btn_rst and power_on
```
- Expected: `G30107 reset_group_root_mismatch`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:7:1`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
```
- Why better: A reset group promises that its members assert together; that holds only for one root source, and the group is what lets a `handshake` treat both sides as reset at once.
- Test stanza (`conformance/galena/G30107_reset_group_root_mismatch/expect.toml`):
```toml
schema = 1
code = "G30107"
slug = "reset_group_root_mismatch"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:7:1"
message_contains = ["all_rst", "board.btn_rst", "power_on"]
witness = {}
[accept]
allow = []
```

### A58. `G30108 pin_as_clock`
- Bug class: A data pin (an SPI slave clock) bound as a clock domain.
- Evidence: (no mined commit; rule from 6.7, Clocks come from the oscillator only)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, sck: { from: board.bus_sck, buffer: .global } },   // data field as a clock
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, sck_rst: { from: board.btn_rst, sync: sck, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Expected: `G30108 pin_as_clock`, layer galena stage 3 (clocks), emitter `galena`, at `src/main.gln:3:84`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global } },   // bus_sck oversampled in sys (f_sys >= 4 * f_sck)
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: A pin clock has no oscillator band and no derived constraint; oversampling it in a board-clocked domain keeps every edge inside the one timing model galena proves.
- Test stanza (`conformance/galena/G30108_pin_as_clock/expect.toml`):
```toml
schema = 1
code = "G30108"
slug = "pin_as_clock"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:3:84"
message_contains = ["bus_sck", "clock"]
witness = {}
[accept]
allow = []
```

### A59. `G30109 inst_domain_missing`
- Bug class: A file-level instance in a two-domain fabric that does not say which domain it runs in.
- Evidence: (no mined commit; rule from 6.3, `inst` row)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
module blink(led: out bool) on sys {
    state t: u24 = 0;
    t +%= 1;
    state led_r: bool = false; led_r = t.as_bits()[23:23].bool(); led = led_r;
}
inst b = blink(led: board.led);              // two domains in the fabric, no `on`
```
- Fixtures: the fabric fixture; `board_netlist` with an `led` field.
- Expected: `G30109 inst_domain_missing`, layer galena stage 3 (domains), emitter `galena`, at `src/main.gln:7:1`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
module blink(led: out bool) on sys {
    state t: u24 = 0;
    t +%= 1;
    state led_r: bool = false; led_r = t.as_bits()[23:23].bool(); led = led_r;
}
inst b = blink(led: board.led) on sys;
```
- Why better: The implicit `top` has no single domain once the fabric has two; stating `on sys` keeps the instance domain a written fact, never a pick.
- Test stanza (`conformance/galena/G30109_inst_domain_missing/expect.toml`):
```toml
schema = 1
code = "G30109"
slug = "inst_domain_missing"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:7:1"
message_contains = ["inst", "on"]
witness = {}
[accept]
allow = []
```

### A60. `G30110 reset_group_splits_handshake`
- Bug class: A handshake whose two sides are reset by unrelated resets, so an in-flight request is lost on one side and held on the other.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
module xfer(src: Stream<u16> at cap, y: out Stream<u16>) on sys {
    let h = handshake#(stages: 2, dst: sys)(src, reset: group);   // no reset_group holds sys_rst and cap_rst
    h -> y;
}
```
- Expected: `G30110 reset_group_splits_handshake`, layer galena stage 3 (resets), emitter `galena`, at `src/main.gln:8:13`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, cap: { from: board.osc, pll: 200MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
module xfer(src: Stream<u16> at cap, y: out Stream<u16>) on sys {
    let h = handshake#(stages: 2, dst: sys)(src, reset: group);
    h -> y;
}
```
- Why better: Putting both sides under one reset group makes a one-sided reset impossible by declaration, which is the only way a request in flight is neither lost nor duplicated.
- Test stanza (`conformance/galena/G30110_reset_group_splits_handshake/expect.toml`):
```toml
schema = 1
code = "G30110"
slug = "reset_group_splits_handshake"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:8:13"
message_contains = ["handshake", "sys_rst", "cap_rst"]
witness = {}
[accept]
allow = []
```

### A61. `G30201 sync_stages_unsafe`
- Bug class: A one-flop synchronizer.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
module sync1(a: bool at async(btn), q: out bool) on sys {
    q = ff_sync#(stages: 1, dst: sys)(a, init: false, reset: dst);
}
```
- Expected: `G30201 sync_stages_unsafe`, layer galena stage 3 (synchronizers), emitter `galena`, at `src/main.gln:2:18`.
- Correct galena (`accept/src/main.gln`):
```galena
module sync1(a: bool at async(btn), q: out bool) on sys {
    q = ff_sync#(stages: 2, dst: sys)(a, init: false, reset: dst);
}
```
- Why better: One flop gives a metastable value no settling time; two stages is the floor, written, never defaulted, and not waivable.
- Test stanza (`conformance/galena/G30201_sync_stages_unsafe/expect.toml`):
```toml
schema = 1
code = "G30201"
slug = "sync_stages_unsafe"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:18"
message_contains = ["stages", "2"]
witness = {}
[accept]
allow = []
```

### A62. `G40101 match_overlap`
- Bug class: Two `match` arms that both claim one value, so arm order silently decides.
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
module dec(x: int<0..=3>, q: out u8) on sys {
    q = match x { 0..=2 => 1, 2..=3 => 2 };   // 2 is in both arms
}
```
- Expected: `G40101 match_overlap`, layer galena stage 4 (match), emitter `galena`, at `src/main.gln:2:31`.
- Correct galena (`accept/src/main.gln`):
```galena
module dec(x: int<0..=3>, q: out u8) on sys {
    q = match x { 0..=2 => 1, 3 => 2 };
}
```
- Why better: Arms are disjoint, so the reader never has to know a priority rule; the solver names the overlapping value.
- Test stanza (`conformance/galena/G40101_match_overlap/expect.toml`):
```toml
schema = 1
code = "G40101"
slug = "match_overlap"
emitter = "galena"
stage = 4
[[refuse]]
at = "src/main.gln:2:31"
message_contains = ["match x", "2"]
witness = { value = "2" }
[accept]
allow = []
```

### A63. `G40102 match_not_exhaustive`
- Bug class: A state decode that forgets one state, leaving its output a latent latch.
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
enum Tx { .idle, .start, .data, .stop }
module tx_line(st: Tx, line: out bool) on sys {
    line = match st { .idle => true, .start => false, .data => false };   // .stop missing
}
```
- Expected: `G40102 match_not_exhaustive`, layer galena stage 4 (match), emitter `galena`, at `src/main.gln:3:12`.
- Correct galena (`accept/src/main.gln`):
```galena
enum Tx { .idle, .start, .data, .stop }
module tx_line(st: Tx, line: out bool) on sys {
    line = match st { .idle => true, .start => false, .data => false, .stop => true };
}
```
- Why better: A missed transition is a non-exhaustive `match`, refused with the missing value, instead of an inferred latch found in synthesis warnings.
- Test stanza (`conformance/galena/G40102_match_not_exhaustive/expect.toml`):
```toml
schema = 1
code = "G40102"
slug = "match_not_exhaustive"
emitter = "galena"
stage = 4
[[refuse]]
at = "src/main.gln:3:12"
message_contains = ["match st", ".stop"]
witness = { value = ".stop" }
[accept]
allow = []
```

### A64. `G40201 unreachable_state`
- Bug class: A state machine with a state no parameter value can reach (dead logic that hides a missing transition).
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
enum Ph { .idle, .run, .dead }
module ph(go: bool, q: out bool) on sys {
    state s: Ph = .idle;
    match s { .idle => { if go { s = .run; } }, .run => { if not go { s = .idle; } }, .dead => { s = .idle; } }
    q = match s { .idle => false, .run => true, .dead => false };
}
```
- Expected: `G40201 unreachable_state`, layer galena stage 4 (reachability), emitter `galena`, at `src/main.gln:1:24`.
- Correct galena (`accept/src/main.gln`):
```galena
enum Ph { .idle, .run }
module ph(go: bool, q: out bool) on sys {
    state s: Ph = .idle;
    match s { .idle => { if go { s = .run; } }, .run => { if not go { s = .idle; } } }
    q = match s { .idle => false, .run => true };
}
```
- Why better: The extracted table lists every unreachable state; one that no parameter value reaches is an error, so a forgotten transition into it cannot hide as dead code.
- Test stanza (`conformance/galena/G40201_unreachable_state/expect.toml`):
```toml
schema = 1
code = "G40201"
slug = "unreachable_state"
emitter = "galena"
stage = 4
[[refuse]]
at = "src/main.gln:1:24"
message_contains = [".dead", "unreachable"]
witness = {}
[accept]
allow = []
```

### A65. `G50101 comb_depth_exceeded`
- Bug class: A pipe stage with more logic levels than its declared depth budget.
- Evidence: (no mined commit; rule from 6.6, Depth row)
- Naive galena (`refuse/src/main.gln`):
```galena
module mac(a: Stream<u32>, b: Stream<u32>, c: Stream<u64>, y: out Stream<u65>) on sys latency 2 ii 1 depth <= 6levels {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    y.data @ 2 = p @ 1 + c1 @ 1;              // 64-bit carry chain in one stage
}
```
- Expected: `G50101 comb_depth_exceeded`, layer galena stage 5 (structural timing), emitter `galena`, at `src/main.gln:1:102`.
- Correct galena (`accept/src/main.gln`):
```galena
#[galena.retime]                             // retiming spreads the carry chain over the added stage
module mac(a: Stream<u32>, b: Stream<u32>, c: Stream<u64>, y: out Stream<u65>) on sys latency 3 ii 1 depth <= 6levels {
    let p @ 1 = (a.data @ 0) * (b.data @ 0);
    let c1 @ 1 = c.data @ 0;
    let s @ 2 = p @ 1 + c1 @ 1;
    y.data @ 3 = s @ 2;
}
```
- Why better: Levels are counted exactly on the IR before mapping, so a depth budget is checked at the source line instead of read off a place-and-route report.
- Test stanza (`conformance/galena/G50101_comb_depth_exceeded/expect.toml`):
```toml
schema = 1
code = "G50101"
slug = "comb_depth_exceeded"
emitter = "galena"
stage = 5
[[refuse]]
at = "src/main.gln:1:102"
message_contains = ["levels", "6"]
witness = { limit = "6" }
[accept]
allow = []
```

### A66. `G50201 relax_unproved`
- Bug class: A multicycle claim on a path whose source register loads every cycle.
- Evidence: (no mined commit; rule from 6.7, Constraints are derived)
- Naive galena (`refuse/src/main.gln`):
```galena
module divx(a: u16, y: out u16) on sys {
    state div_en: bool = false;
    state acc: u16 = 0;
    state y_q: u16 = 0;
    div_en = not div_en;                      // asserts every other cycle
    acc = a;                                  // loads every cycle
    if div_en { y_q = acc; }
    y = y_q;
    require multicycle(acc -> y_q, 2cycles) when div_en;
}
```
- Expected: `G50201 relax_unproved`, layer galena stage 5 (multicycle claim), emitter `galena`, at `src/main.gln:9:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module divx(a: u16, y: out u16) on sys {
    state div_en: bool = false;
    state acc: u16 = 0;
    state y_q: u16 = 0;
    div_en = not div_en;
    if div_en { acc = a; }
    if div_en { y_q = acc; }
    y = y_q;
    require multicycle(acc -> y_q, 2cycles) when div_en;
}
```
- Why better: A multicycle path is a claim the compiler proves (enable spacing and both ends loading only under it), never a constraint line pasted on trust.
- Test stanza (`conformance/galena/G50201_relax_unproved/expect.toml`):
```toml
schema = 1
code = "G50201"
slug = "relax_unproved"
emitter = "galena"
stage = 5
[[refuse]]
at = "src/main.gln:9:5"
message_contains = ["acc", "div_en"]
witness = {}
[accept]
allow = []
```

### A67. `G60101 require_failed`
- Bug class: An immediate check in logic that a reachable state breaks (a counter assumed to stop at 9).
- Evidence: (no mined commit; rule from 6.5, Immediate checks in logic, and 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
module bcd(q: out u4) on sys {
    state c: u4 = 0;
    c +%= 1;
    q = c;
    assert c <= 9;                            // c reaches 10
}
```
- Expected: `G60101 require_failed`, layer galena stage 6 (requirements), emitter `galena`, at `src/main.gln:5:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module bcd(q: out int<0..=9>) on sys {
    state c: int<0..=9> = 0;             // wraps 9 -> 0 by its type
    c +%= 1;
    q = c;
    assert c <= 9;
}
```
- Why better: A failed check is refuted with its witness trace, and `require` codes are never waivable; the fix moves the bound into the type, where it holds by construction.
- Test stanza (`conformance/galena/G60101_require_failed/expect.toml`):
```toml
schema = 1
code = "G60101"
slug = "require_failed"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:5:5"
message_contains = ["c <= 9"]
witness = {}
[accept]
allow = []
```

### A68. `G60102 test_clock_reset_undriven`
- Bug class: A test that runs a clocked module with no clock or reset to drive it.
- Evidence: (no mined commit; rule from 6.9, Tests, Undriven input row)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { q = not a; }
test inv_t for inv runs [sim] {               // workspace has no fabric: no runner default for sys
    drive a: seq(true, false);
    expect follows: q == false within 1cycles;
}
```
- Fixtures: no fabric file in `refuse/`; `accept/` adds the fabric fixture and keeps `src/main.gln` unchanged.
- Expected: `G60102 test_clock_reset_undriven`, layer galena stage 6 (tests), emitter `galena`, at `src/main.gln:2:1`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { q = not a; }
test inv_t for inv runs [sim] {               // sys and sys_rst from the fabric fixture
    drive a: seq(true, false);
    expect follows: q == false within 1cycles;
}
```
- Why better: Undriven data inputs hold zero, but a clock or reset is never invented: the test runs on the fabric the design declares or it does not run.
- Test stanza (`conformance/galena/G60102_test_clock_reset_undriven/expect.toml`):
```toml
schema = 1
code = "G60102"
slug = "test_clock_reset_undriven"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:1"
message_contains = ["inv_t", "sys"]
witness = {}
[accept]
allow = []
```

### A69. `G60201 fifo_depth_not_pow2`
- Bug class: An asynchronous FIFO with a depth that is not a power of 2, breaking the Gray-pointer full and empty logic.
- Evidence: (no mined commit; rule from 6.7, The six crossing primitives)
- Naive galena (`refuse/src/main.gln`):
```galena
module rx(src: Stream<u8> at cap, y: out Stream<u8>) on sys {
    src -> q: async_fifo#(depth: 12, stages: 2, dst: sys)(reset: write_side) on_full block -> y;
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G60201 fifo_depth_not_pow2`, layer galena stage 6 (FIFOs), emitter `galena`, at `src/main.gln:2:27`.
- Correct galena (`accept/src/main.gln`):
```galena
module rx(src: Stream<u8> at cap, y: out Stream<u8>) on sys {
    src -> q: async_fifo#(depth: 16, stages: 2, dst: sys)(reset: write_side) on_full block -> y;
}
```
- Why better: Gray pointers change one bit per step only over a power-of-2 range; the depth is refused, never rounded, so the buffer size in the source is the size built.
- Test stanza (`conformance/galena/G60201_fifo_depth_not_pow2/expect.toml`):
```toml
schema = 1
code = "G60201"
slug = "fifo_depth_not_pow2"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:27"
message_contains = ["depth", "12"]
witness = { depth = "12" }
[accept]
allow = []
```

### A70. `G60301 read_during_write_across_domains`
- Bug class: A dual-clock memory that assumes a read-during-write result across unrelated clocks.
- Evidence: (no mined commit; rule from 6.3, Memories)
- Naive galena (`refuse/src/main.gln`):
```galena
module xbuf_m(q: out u8) on sys {
    mem xbuf: mem<u8, 512> { kind: .block, read_latency: 1cycles, ports: [w at cap, r at sys], read_during_write: .old };
    // ..
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G60301 read_during_write_across_domains`, layer galena stage 6 (memories), emitter `galena`, at `src/main.gln:2:96`.
- Correct galena (`accept/src/main.gln`):
```galena
module xbuf_m(q: out u8) on sys {
    mem xbuf: mem<u8, 512> { kind: .block, read_latency: 1cycles, ports: [w at cap, r at sys], read_during_write: .refused };
    // ..
}
```
- Why better: No target defines old or new data across unrelated clocks; `.refused` turns a same-address collision into a simulation fault with the cycle and address.
- Test stanza (`conformance/galena/G60301_read_during_write_across_domains/expect.toml`):
```toml
schema = 1
code = "G60301"
slug = "read_during_write_across_domains"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:96"
message_contains = ["xbuf", "read_during_write .refused"]
witness = {}
[accept]
allow = []
```

### A71. `G60302 read_during_write_missing`
- Bug class: A memory with no stated read-during-write behaviour, left to the target to pick.
- Evidence: (no mined commit; rule from 6.3, Memories)
- Naive galena (`refuse/src/main.gln`):
```galena
module tbl_m(q: out u32) on sys {
    mem tbl: mem<u32, 1024> { kind: .block, read_latency: 1cycles, ports: [rw] };
    // ..
}
```
- Expected: `G60302 read_during_write_missing`, layer galena stage 6 (memories), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module tbl_m(q: out u32) on sys {
    mem tbl: mem<u32, 1024> { kind: .block, read_latency: 1cycles, ports: [rw], read_during_write: .old };
    // ..
}
```
- Why better: Old-data versus write-first differs between block RAM families; writing `read_during_write` makes simulation and silicon agree by declaration.
- Test stanza (`conformance/galena/G60302_read_during_write_missing/expect.toml`):
```toml
schema = 1
code = "G60302"
slug = "read_during_write_missing"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:5"
message_contains = ["tbl", "read_during_write"]
witness = {}
[accept]
allow = []
```

### A72. `G70101 refines_counterexample`
- Bug class: An implementation that lets `tick` win over `clear`, contradicting its model.
- Evidence: (no mined commit; rule from 6.4, Refutation row)
- Naive galena (`refuse/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if tick { c +%= 1; } else if clear { c = 0; }   // tick wins over clear
        count = c;
    }
}
```
- Expected: `G70101 refines_counterexample`, layer galena stage 7 (refinement), emitter `galena`, at `src/main.gln:7:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
```
- Why better: The refinement monitor runs in every `sim` and `twin(impl)` run, so a test that never mentions the model still refutes the priority bug, with the impl step and the action it failed to take.
- Test stanza (`conformance/galena/G70101_refines_counterexample/expect.toml`):
```toml
schema = 1
code = "G70101"
slug = "refines_counterexample"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:7:5"
message_contains = ["pulse_count", "clr"]
witness = {}
[accept]
allow = ["G70102"]
```

### A73. `G70102 action_uncovered`
- Bug class: A model action no test ever fires (the clear path of a counter never exercised).
- Evidence: (no mined commit; rule from 6.4, Generated coverage)
- Naive galena (`refuse/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
test counts for pulse_count runs [sim] { drive tick: seq(true, true, false); expect two: count == 2 within 3cycles; }
```
- Fixtures: the fabric fixture.
- Expected: `G70102 action_uncovered`, layer galena stage 7 (coverage), emitter `galena`, at `src/main.gln:4:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
test counts for pulse_count runs [sim] { drive tick: seq(true, true, false, false); drive clear: seq(false, false, false, true); expect zero: count == 0 within 4cycles; }
```
- Why better: The model is the coverage plan: each action is an obligation that is covered, waived with a counted waiver, or open, never a line-coverage percentage.
- Test stanza (`conformance/galena/G70102_action_uncovered/expect.toml`):
```toml
schema = 1
code = "G70102"
slug = "action_uncovered"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:4:9"
message_contains = ["clr", "missing_evidence"]
witness = {}
[accept]
allow = []
```

### A74. `G70103 model_required`
- Bug class: A module whose register map is published to firmware with no model of what the registers do.
- Evidence: (no mined commit; rule from 6.4, When a model is required)
- Naive galena (`refuse/src/main.gln`):
```galena
module ctrl(bus: esc_f_bus.Axil, led: out bool) on sys {
    regmap regs on bus { on_off: bool rw; }
    led = regs.on_off;
}
inst bus_link = esc_f_bus.link#(f_sck_max: 10MHz)(sck: board.bus_sck, cs_n: board.bus_cs_n, mosi: board.bus_mosi, miso: board.bus_miso) on sys;   // the 6.11.2 register-link slave
inst c = ctrl(bus: bus_link.bus) on sys;      // `led` left out, read as `c.led` (6.3)
carry regmap = c.regs.schema();               // published: firmware reads this map
```
- Fixtures: the fabric fixture.
- Expected: `G70103 model_required`, layer galena stage 7 (intent), emitter `galena`, at `src/main.gln:1:8`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctrl(bus: esc_f_bus.Axil, led: out bool) on sys {
    regmap regs on bus { on_off: bool rw; }
    model { state on: bool = false; action set when regs.on_off.wr { on = regs.on_off.wr.data; } }
    impl refines model map { on = regs.on_off.value } { led = regs.on_off; }
}
inst bus_link = esc_f_bus.link#(f_sck_max: 10MHz)(sck: board.bus_sck, cs_n: board.bus_cs_n, mosi: board.bus_mosi, miso: board.bus_miso) on sys;   // the 6.11.2 register-link slave
inst c = ctrl(bus: bus_link.bus) on sys;      // `led` left out, read as `c.led` (6.3)
carry regmap = c.regs.schema();
```
- Why better: What firmware relies on is the `device_model` the model exports; a published map without one would leave quartzite checking register sequences against nothing.
- Test stanza (`conformance/galena/G70103_model_required/expect.toml`):
```toml
schema = 1
code = "G70103"
slug = "model_required"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["ctrl", "regmap", "model"]
witness = {}
[accept]
allow = ["G70102"]
```

### A75. `G70104 memmap_overlap`
- Bug class: Two placed register blocks whose address ranges intersect.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
    uart1: Uart base 0x410;                   // uart0 spans 0x400..=0x413
}
```
- Expected: `G70104 memmap_overlap`, layer galena stage 7 (memory map), emitter `galena`, at `src/main.gln:8:5`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
    uart1: Uart base 0x500;
}
```
- Why better: Regmaps carry offsets only and the memmap places them, so an overlap is computed from sizes the compiler knows, not discovered as aliased writes on the bench.
- Test stanza (`conformance/galena/G70104_memmap_overlap/expect.toml`):
```toml
schema = 1
code = "G70104"
slug = "memmap_overlap"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:8:5"
message_contains = ["uart0", "uart1"]
witness = {}
[accept]
allow = []
```

### A76. `G70105 todo_at_release`
- Bug class: A placeholder body shipped in a release build.
- Evidence: (no mined commit; rule from 6.4, Unwritten bodies)
- Naive galena (`refuse/src/main.gln`):
```galena
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    impl todo;
}
```
- Fixtures: the case runs `lithos check --release --format json` (the code fires only in a release build).
- Expected: `G70105 todo_at_release`, layer galena stage 7 (release), emitter `galena`, at `src/main.gln:2:5`.
- Correct galena (`accept/src/main.gln`):
```galena
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    impl { y = x; }
}
```
- Why better: A `todo` body compiles with a stub so the rest of the design can be checked, and the release gate refuses it, so a stub never ships.
- Test stanza (`conformance/galena/G70105_todo_at_release/expect.toml`):
```toml
schema = 1
code = "G70105"
slug = "todo_at_release"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:2:5"
message_contains = ["todo", "release"]
witness = {}
[accept]
allow = []
```

### A77. `G70106 memmap_out_of_range`
- Bug class: A block placed past the end of the bus address space.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0xFF0;                   // 0xFF0 + 0x14 exceeds the 12-bit Apb3 address
}
```
- Expected: `G70106 memmap_out_of_range`, layer galena stage 7 (memory map), emitter `galena`, at `src/main.gln:7:5`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Ctrl: u32 { enable: bool, _: u31 }
regmap Uart {
    ctrl: Ctrl rw;
    data @ 0x10: u8 wo;
}
memmap soc on Apb3 {
    uart0: Uart base 0x400;
}
```
- Why better: The bus proto fixes the address width, so a block that cannot be decoded is refused at placement instead of wrapping onto another block.
- Test stanza (`conformance/galena/G70106_memmap_out_of_range/expect.toml`):
```toml
schema = 1
code = "G70106"
slug = "memmap_out_of_range"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:7:5"
message_contains = ["uart0", "12"]
witness = {}
[accept]
allow = []
```

### A78. `G70107 regfield_access_misuse`
- Bug class: Logic reading the stored value of a write-only data register.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
module tx(bus: Apb3, q: out u8) on sys {
    regmap regs on bus { data: u8 wo; }
    q = regs.data.value;                      // .value of a wo field
}
```
- Expected: `G70107 regfield_access_misuse`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:3:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module tx(bus: Apb3, q: out u8) on sys {
    regmap regs on bus { data: u8 wo; }
    state last: u8 = 0;
    if regs.data.wr { last = regs.data.wr.data; }
    q = last;
}
```
- Why better: The access word fixes which handles exist; a `wo` push register exposes its write strobe and data, so logic cannot read a value software never stores.
- Test stanza (`conformance/galena/G70107_regfield_access_misuse/expect.toml`):
```toml
schema = 1
code = "G70107"
slug = "regfield_access_misuse"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:3:9"
message_contains = ["data", "wo"]
witness = {}
[accept]
allow = []
```

### A79. `G70108 regfield_access_reserved`
- Bug class: A soft-block field using an access word galena has no lowering for.
- Evidence: (no mined commit; rule from 6.8, Field handles and access)
- Naive galena (`refuse/src/main.gln`):
```galena
layout Irq: u32 { kick: bool w1s, _: u31 }
module irqs(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { irq: Irq rw; }
    q = regs.irq.kick.value;
}
```
- Expected: `G70108 regfield_access_reserved`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:1:30`.
- Correct galena (`accept/src/main.gln`):
```galena
layout Irq: u32 { kick: bool w1c, _: u31 }
module irqs(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { irq: Irq rw; }
    regs.irq.kick.hw_set(false);
    q = regs.irq.kick.value;
}
```
- Why better: Only the access words galena can lower are legal on a soft block, so the C header, the SVD export and the hardware agree on what a write does.
- Test stanza (`conformance/galena/G70108_regfield_access_reserved/expect.toml`):
```toml
schema = 1
code = "G70108"
slug = "regfield_access_reserved"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:1:30"
message_contains = ["w1s", "kick"]
witness = {}
[accept]
allow = []
```

### A80. `C53706 sense_fact_restated`
- Bug class: A galena design restating a sense-chain number the board already publishes.
- Evidence: (no mined commit; rule from 6.10, imports rows, and CANON K3)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
carry i_a.t_valid: Register computed_from [] = 2.26us;   // t_valid is a SenseChain field of cuprite:esc_f@r1.i_a
```
- Expected: `C53706 sense_fact_restated`, layer galena stage 7, reader role (cuprite-owned code, CANON K3), emitter `galena`, at `src/main.gln:2:7`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
const t_valid_i_a = board.i_a.t_valid;        // read through the board carry, never authored
```
- Why better: One owner per fact: a sense-chain number authored twice drifts the day the board changes, and the window proof would read the stale copy.
- Test stanza (`conformance/galena/C53706_sense_fact_restated/expect.toml`):
```toml
schema = 1
code = "C53706"
slug = "sense_fact_restated"
emitter = "galena"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:2:7"
message_contains = ["t_valid", "i_a"]
witness = {}
[accept]
allow = []
```

### A81. `C53710 driver_setting_restated`
- Bug class: A galena design authoring the gate driver dead-time setting instead of reading the driver carry.
- Evidence: (no mined commit; rule from 6.10, imports rows, 6.11.1.3, and CANON K3, K6b)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
carry drv.driver_config: DriverConfig computed_from [] = { t_dead_drv: 50ns..=100ns };   // restates DriverConfig@1
```
- Expected: `C53710 driver_setting_restated`, layer galena stage 7, reader role (cuprite-owned code, CANON K3), emitter `galena`, at `src/main.gln:2:7`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
const t_dead_drv = board.drv.driver_config.t_dead_drv;   // the K6b dead-time proof reads the same carry
```
- Why better: The dead-time proof reads `DriverConfig@1` from the board; a second authored copy would let the proof and the driver disagree about the same register.
- Test stanza (`conformance/galena/C53710_driver_setting_restated/expect.toml`):
```toml
schema = 1
code = "C53710"
slug = "driver_setting_restated"
emitter = "galena"
stage = 5
emitter_stage = 7
[[refuse]]
at = "src/main.gln:2:7"
message_contains = ["driver_config", "drv"]
witness = {}
[accept]
allow = []
```

### A82. `G80101 impl_timing_failed`
- Bug class: A timing claim refuted by the locked place-and-route result.
- Evidence: (no mined commit; rule from 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `refuse/carries/impl_result.json` (`seed: 1`) with worst setup slack `-0.8ns` on path `acc -> y`; `accept/carries/impl_result.json` from the run of the accept source, in which the product `acc` is registered before `y`, with worst setup slack `+1.1ns` (above the kit's `timing_margin` of 0.5 ns).
- Expected: `G80101 impl_timing_failed`, layer galena stage 8 (implementation result), emitter `galena`, at `src/main.gln:1:9`.
- Correct galena (`accept/src/main.gln`):
```galena
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);   // same claim; the accept design registers `acc` before `y` (src/dp.gln)
```
- Why better: Timing is a claim checked against a hash-pinned result, with the failing path named, not a log line someone read once.
- Test stanza (`conformance/galena/G80101_impl_timing_failed/expect.toml`):
```toml
schema = 1
code = "G80101"
slug = "impl_timing_failed"
emitter = "galena"
stage = 8
[[refuse]]
at = "src/main.gln:1:9"
message_contains = ["fmax_met", "slack"]
witness = { slack = "-0.8ns" }
[accept]
allow = []
```

### A83. `G80102 impl_result_stale`
- Bug class: A timing claim read from a place-and-route result of an older source.
- Evidence: (no mined commit; rule from 6.9)
- Naive galena (`refuse/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { state r: bool = false; r = not a; q = r; }    // edited after impl_result was locked
require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `refuse/carries/impl_result.json` whose request hash names the previous source; `accept/carries/impl_result.json` from a rerun (`gln build`) of this source, which is otherwise unchanged.
- Expected: `G80102 impl_result_stale`, layer galena stage 8 (implementation result), emitter `galena`, at `src/main.gln:2:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module inv(a: bool, q: out bool) on sys { state r: bool = false; r = not a; q = r; }
require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(top);
```
- Why better: The result is request-hashed, so a claim about a netlist that no longer exists is refused until the flow reruns, and the gutter falls back to `est`.
- Test stanza (`conformance/galena/G80102_impl_result_stale/expect.toml`):
```toml
schema = 1
code = "G80102"
slug = "impl_result_stale"
emitter = "galena"
stage = 8
[[refuse]]
at = "src/main.gln:2:9"
message_contains = ["impl_result", "fmax_met"]
witness = {}
[accept]
allow = []
```

### A84. `G90101 target_cannot_honor`
- Bug class: A PLL output frequency no multiplier and divider of the kit can reproduce exactly.
- Evidence: (no mined commit; rule from 6.7, PLL search)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 123.456MHz, buffer: .global } },   // 123.456 / 100 needs a divider beyond the part's range
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Expected: `G90101 target_cannot_honor`, layer galena stage 9 (target kit), emitter `galena`, at `src/main.gln:3:38`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 125MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: `at` is exact or refused, with the nearest achievable frequencies named, so a dead-time or baud count is never derived from a frequency the PLL does not make.
- Test stanza (`conformance/galena/G90101_target_cannot_honor/expect.toml`):
```toml
schema = 1
code = "G90101"
slug = "target_cannot_honor"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:3:38"
message_contains = ["123.456MHz", "pll"]
witness = {}
[accept]
allow = []
```

### A84b. `G90110 part_not_in_kit`
- Bug class: A `target:` kit for a family other than the board's FPGA part, so the flow would build a bitstream for a die the board does not mount.
- Evidence: (no mined commit; rule from 6.7, Target kit, kit fact `parts`, decision GA-37)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 125MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ice40up@0,                                       // esc_f mounts an ECP5 part
}
```
- Expected: `G90110 part_not_in_kit` (formerly `G90101 target_cannot_honor` note `part_family`, decision GA-66), layer galena stage 9 (target kit), emitter `galena`, at `src/main.gln:5:13`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 125MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
```
- Why better: the part comes from the board carry (Q413) and `target:` names only the family kit, so a kit that cannot build that part is refused before any flow runs.
- Test stanza (`conformance/galena/G90110_part_not_in_kit/expect.toml`):
```toml
schema = 1
code = "G90110"
slug = "part_not_in_kit"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:5:13"
message_contains = ["part_not_in_kit", "lattice.ice40up@0"]
witness = {}
[accept]
allow = []
```

### A85. `G90102 clock_region`
- Bug class: A regional clock reaching loads outside its clock region.
- Evidence: (no mined commit; rule from 6.7, typed clock buffers)
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, io: { from: board.osc, pll: 25MHz, buffer: .regional(near: board.osc) } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, io_rst: { from: board.btn_rst, sync: io, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, io_rst }
module blink(led: out bool) on io { state t: u24 = 0; t +%= 1; led = t[23:23] == 0b1; }
inst b = blink(led: board.led) on io;
```
- Fixtures: `pin_map` places `led` in a bank outside the clock region nearest `osc`.
- Expected: `G90102 clock_region`, layer galena stage 9 (clock regions), emitter `galena`, at `src/main.gln:3:115`.
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;
fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global }, io: { from: board.osc, pll: 25MHz, buffer: .global } },
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles }, io_rst: { from: board.btn_rst, sync: io, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, io_rst }
module blink(led: out bool) on io { state t: u24 = 0; t +%= 1; led = t[23:23] == 0b1; }
inst b = blink(led: board.led) on io;
```
- Why better: Placement belongs to cuprite, so the refusal names the pin assignments that put the load out of region (or offers `buffer: .global`) instead of failing in place-and-route.
- Test stanza (`conformance/galena/G90102_clock_region/expect.toml`):
```toml
schema = 1
code = "G90102"
slug = "clock_region"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:3:115"
message_contains = ["io", "led"]
witness = {}
[accept]
allow = []
```

### A86. `G90103 raw_constraint`
- Bug class: A hand-written pin constraint file in the source set.
- Evidence: (no mined commit; rule from 6.7, Constraints are derived, and 6.15)
- Naive galena (`refuse/src/pins.lpf, beside an otherwise valid `src/main.gln``):
```text
LOCATE COMP "led" SITE "A2";
```
- Expected: `G90103 raw_constraint`, layer galena stage 9 (constraints), emitter `galena`, at `src/pins.lpf:1:1`.
- Correct galena (`accept/: the same workspace without `src/pins.lpf``):
```text
// no src/pins.lpf: the led location comes from the cuprite pin_map and the kit emits the LPF line
```
- Why better: Every constraint line is generated from `fabric`, `pin_map` and the crossing primitives, so a pasted line cannot silently disagree with the board.
- Test stanza (`conformance/galena/G90103_raw_constraint/expect.toml`):
```toml
schema = 1
code = "G90103"
slug = "raw_constraint"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/pins.lpf:1:1"
message_contains = ["pins.lpf", "raw"]
witness = {}
[accept]
allow = []
```

### A87. `G90104 powerup_init_unsupported`
- Bug class: A register power-up value on a target kit that cannot load initial values at configuration.
- Evidence: (no mined commit; rule from 6.3, `= v noreset` row, and 6.7, Target kit)
- Naive galena (`refuse/src/main.gln`):
```galena
module blink(led: out bool) on sys {
    state phase: bool = true noreset;      // needs powerup_init
    phase = not phase;
    led = phase;
}
```
- Fixtures: the fabric fixture with `target:` naming the conformance kit `conformance.no_init@0`, whose kit fact is `powerup_init: unsupported` (a test kit shipped with the conformance suite; both v0 product kits declare `supported`).
- Expected: `G90104 powerup_init_unsupported`, layer galena stage 9 (target kit), emitter `galena`, at `src/main.gln:2:30`.
- Correct galena (`accept/src/main.gln`):
```galena
module blink(led: out bool) on sys {
    state phase: bool = true;                 // reset value, loaded by the domain reset
    phase = not phase;
    led = phase;
}
```
- Why better: Whether a flop starts at its `init` is a kit fact printed in every build report, so a design that depends on it is refused on a kit that cannot honour it.
- Test stanza (`conformance/galena/G90104_powerup_init_unsupported/expect.toml`):
```toml
schema = 1
code = "G90104"
slug = "powerup_init_unsupported"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:2:30"
message_contains = ["phase", "powerup_init"]
witness = {}
[accept]
allow = []
```

### A88. `G90105 constraint_unsupported`
- Bug class: An interface field the board never binds to a pin, so its location line cannot be emitted.
- Evidence: (no mined commit; rule from 6.10 and 6.15, The v0 ECP5 kit)
- Naive galena (`refuse/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    led: out bool { io_standard: .lvcmos33, drive: 8mA },
    led2: out bool { io_standard: .lvcmos33, drive: 8mA },       // pin_map binds no ball to led2
} source "blink ICD r1";
```
- Fixtures: `pin_map` of `cuprite:esc_f@r1` binds `osc` and `led` only.
- Expected: `G90105 constraint_unsupported`, layer galena stage 9 (constraints), emitter `galena`, at `src/main.gln:4:5`.
- Correct galena (`accept/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    led: out bool { io_standard: .lvcmos33, drive: 8mA },
} source "blink ICD r1";
```
- Why better: The ECP5 pin reader ignores lines that name nothing, so the kit checks that every field produced its line; an unbound pin is refused instead of floating.
- Test stanza (`conformance/galena/G90105_constraint_unsupported/expect.toml`):
```toml
schema = 1
code = "G90105"
slug = "constraint_unsupported"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:4:5"
message_contains = ["led2", "pin_map"]
witness = {}
[accept]
allow = []
```

### A89. `G90106 ip_version_unpinned`
- Bug class: Importing an IP package with no pinned version.
- Evidence: (no mined commit; rule from 6.4, Versions)
- Naive galena (`refuse/src/main.gln`):
```galena
use dsp_lib.fir;                            // lithos.toml lists dsp_lib with no version
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    inst f = fir#(taps: 16)(x: x, y: y);
}
```
- Fixtures: `refuse/lithos.toml` lists `dsp_lib` without a version; `accept/lithos.toml` pins `dsp_lib = "1.4.2"` and `accept/lithos.lock` holds its hash; `src/main.gln` is unchanged.
- Expected: `G90106 ip_version_unpinned`, layer galena stage 9 (versions), emitter `galena`, at `src/main.gln:1:5`.
- Correct galena (`accept/src/main.gln`):
```galena
use dsp_lib.fir;                            // pinned 1.4.2 in lithos.toml and lithos.lock
module filt(x: fixed<i15, frac: 12>, y: out fixed<i15, frac: 12>) on sys {
    inst f = fir#(taps: 16)(x: x, y: y);
}
```
- Why better: An imported module elaborates inside the design, so its version is part of what was built; the pin makes the build report name the code that was synthesized.
- Test stanza (`conformance/galena/G90106_ip_version_unpinned/expect.toml`):
```toml
schema = 1
code = "G90106"
slug = "ip_version_unpinned"
emitter = "galena"
stage = 9
[[refuse]]
at = "src/main.gln:1:5"
message_contains = ["dsp_lib", "pinned"]
witness = {}
[accept]
allow = []
```

### A90. `R26301 export_unproved`
- Bug class: A `min_gap` spacing obligation exported by a pulse synchronizer that nothing proves.
- Evidence: (no mined commit; rule from 6.7, `pulse_sync` row, and 6.10)
- Naive galena (`refuse/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // exported to the source side
}
```
- Fixtures: the fabric fixture; no carry in `refuse/` proves the export; `accept/carries/carries.toml` holds a `proofs` key whose one `proved` record, from the source design `galena:kick_src` (a prover the workspace does not hold), proves `galena:<design>.kick_x.min_gap` (no `Proof@1` file, lithos 11.11), and `src/main.gln` is unchanged.
- Expected: `R26301 export_unproved`, layer kernel ledger join, emitter `kernel(ledger_join)`, at `src/main.gln:2:67`.
- Correct galena (`accept/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // proved by the source design (the accept `proofs` key)
}
```
- Why better: An export is a debt with a named prover; the join refuses it until that prover returns a proof, so a spacing assumption never passes for free.
- Test stanza (`conformance/lithos/R26301_export_unproved__galena/expect.toml`):
```toml
schema = 1
code = "R26301"
slug = "export_unproved"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 7
[[refuse]]
at = "src/main.gln:2:67"
message_contains = ["min_gap", "kick_x"]
witness = {}
[accept]
allow = []
```

### A91. `R26306 unspecified_at_release`
- Bug class: A module with a model and no implementation that refines it, released as if built.
- Evidence: (no mined commit; rule from 6.4, When a model is required, and the kernel grade `unspecified`)
- Naive galena (`refuse/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
}
```
- Fixtures: the case runs `lithos check --release --format json`.
- Expected: `R26306 unspecified_at_release`, layer kernel release check, emitter `kernel(ledger_join)`, at `src/main.gln:1:8`.
- Correct galena (`accept/src/main.gln`):
```galena
module pulse_count(tick: bool, clear: bool, count: out u16) on sys {
    model {
        state n: u16 = 0;
        action clr when clear { n = 0; }
        action inc when tick and not clear { n = n +% 1; }
    }
    impl refines model map { n = c } {
        state c: u16 = 0;
        if clear { c = 0; } else if tick { c +%= 1; }
        count = c;
    }
}
```
- Why better: A spec with no design behind it grades `unspecified`, the lowest grade, and a release refuses it, so an intent never ships as hardware.
- Test stanza (`conformance/lithos/R26306_unspecified_at_release__galena/expect.toml`):
```toml
schema = 1
code = "R26306"
slug = "unspecified_at_release"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 7
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["pulse_count", "unspecified"]
witness = {}
[accept]
allow = ["G70102"]
```

### A92. `T10103 duration_missing`
- Bug class: A test with a temporal expectation and nothing that ends the run.
- Evidence: (no mined commit; rule from 6.9, Tests, Run length row)
- Naive galena (`refuse/src/main.gln`):
```galena
module blink(led: out bool) on sys { state t: u4 = 0; t +%= 1; led = t[3:3] == 0b1; }
test toggles for blink runs [sim] {
    expect rises: count(led.rose()) in 1..=10;    // no within, no duration, no finite drive
}
```
- Fixtures: the fabric fixture.
- Expected: `T10103 duration_missing`, layer test runner, emitter `runner`, at `src/main.gln:2:1`.
- Correct galena (`accept/src/main.gln`):
```galena
module blink(led: out bool) on sys { state t: u4 = 0; t +%= 1; led = t[3:3] == 0b1; }
test toggles for blink runs [sim] {
    expect rises: count(led.rose()) in 1..=10 within (100cycles at sys);
}
```
- Why better: A run length is derived from the test text, so a test that could never end, or that a timeout would cut at an arbitrary point, is refused before it runs.
- Test stanza (`conformance/lithos/T10103_duration_missing__galena/expect.toml`):
```toml
schema = 1
code = "T10103"
slug = "duration_missing"
emitter = "runner"
stage = 1
emitter_stage = 6
[[refuse]]
at = "src/main.gln:2:1"
message_contains = ["toggles", "run length"]
witness = {}
[accept]
allow = []
```

### A93. `T20103 wave_args_unbound`
- Bug class: Driving a bus with a bare transaction wave whose address and data lanes have no values.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
test apb_write for slave runs [sim] {
    drive bus.req: Apb3.write.wave;           // paddr and pwdata lanes unbound
}
```
- Fixtures: the fabric fixture; `slave` is an `inst` of a module with port `bus: Apb3` (as in 6.5).
- Expected: `T20103 wave_args_unbound`, layer test runner (waves), emitter `runner`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
test apb_write for slave runs [sim] {
    drive bus.req: Apb3.write(0x400, 1).wave;
}
```
- Why better: An argument-bound lane takes its value from the applied transaction; driving the bare wave would invent the address and data.
- Test stanza (`conformance/lithos/T20103_wave_args_unbound__galena/expect.toml`):
```toml
schema = 1
code = "T20103"
slug = "wave_args_unbound"
emitter = "runner"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:2:20"
message_contains = ["Apb3.write", "paddr"]
witness = {}
[accept]
allow = []
```

### A94. `R10320 wave_lanes_ragged`
- Bug class: A wave literal whose lanes have different lengths, so lanes disagree about which cycle is which.
- Evidence: (no mined commit; rule from 6.5, Waves)
- Naive galena (`refuse/src/main.gln`):
```galena
proto Strobe {
    cycle {
        faces { fwd: out { go: bool, data: u8 }, back: in { done: bool } }
        transactions { kick(d: u8) }
        wave kick = "go _/~\\_ ; data<-d x=x ; done __/~\\";   // data lane is 3 cycles, the others 5
    }
}
```
- Expected: `R10320 wave_lanes_ragged`, layer parse (waves), emitter `kernel(syntax)`, at `src/main.gln:5:9`.
- Correct galena (`accept/src/main.gln`):
```galena
proto Strobe {
    cycle {
        faces { fwd: out { go: bool, data: u8 }, back: in { done: bool } }
        transactions { kick(d: u8) }
        wave kick = "go _/~\\_ ; data<-d x==.x ; done __/~\\";
    }
}
```
- Why better: One character is one cycle; equal lane lengths are checked by the one lexer every product shares, so the protocol documentation and the checked waveform cannot drift.
- Test stanza (`conformance/lithos/R10320_wave_lanes_ragged__galena/expect.toml`):
```toml
schema = 1
code = "R10320"
slug = "wave_lanes_ragged"
emitter = "kernel(syntax)"
stage = 1
[[refuse]]
at = "src/main.gln:5:9"
message_contains = ["kick", "lane"]
witness = {}
[accept]
allow = []
```

### A95. `P00101 producer_input_unsupported`
- Bug class: An all-time property sent to a single-clock bounded model checker on a two-clock subject.
- Evidence: (no mined commit; rule from 6.9, Formal grades, and 6.14 R9)
- Naive galena (`refuse/src/main.gln`):
```galena
crossing module flag_x#(src: domain, dst: domain)(d: bool at src, q: out bool at dst)
    assumed(domain_crossing, because: "board-proven synchronizer", expires: "2027-06-01")
    impl vendor "flag_x";
test flag_t for flag_x runs [sim] { expect follows: always (q or not d); }   // BMC over src and dst
```
- Fixtures: the fabric fixture; `src/flag_x.sv` (the wrapped SV module) beside `src/main.gln`.
- Expected: `P00101 producer_input_unsupported`, layer engine adapter (formal producers), emitter `producer`, at `src/main.gln:4:53`.
- Correct galena (`accept/src/main.gln`):
```galena
crossing module flag_x#(src: domain, dst: domain)(d: bool at src, q: out bool at dst)
    assumed(domain_crossing, because: "board-proven synchronizer", expires: "2027-06-01")
    impl vendor "flag_x";
test flag_t for flag_x runs [sim] { drive d: seq(false, true); expect follows: count(q.rose()) in 1..=1 within (10cycles at dst); }
```
- Why better: A single-clock engine refuses input it cannot model, with the reason, instead of silently checking one clock and reporting the property as holding.
- Test stanza (`conformance/lithos/P00101_producer_input_unsupported__galena/expect.toml`):
```toml
schema = 1
code = "P00101"
slug = "producer_input_unsupported"
emitter = "producer"
stage = 0
emitter_stage = 7
[[refuse]]
at = "src/main.gln:4:53"
message_contains = ["flag_x", "clock"]
witness = {}
[accept]
allow = []
```

### A96. `P00206 adapter_tool_unlisted`
- Bug class: A timing result from a closed vendor flow accepted without the policy admitting that tool.
- Evidence: (no mined commit; rule from 6.9, The implementation flow, and 6.15)
- Naive galena (`refuse/src/main.gln`):
```galena
policy { ..std.policy, admit_attested: [] }
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Fixtures: the fabric fixture; `lithos.toml` registers the adapter `[adapters.vivado]`; `refuse/carries/impl_result.json` has posture `attested(vivado, 2026.1)`.
- Expected: `P00206 adapter_tool_unlisted`, layer external evidence adapter, emitter `producer`, at `src/main.gln:1:24`.
- Correct galena (`accept/src/main.gln`):
```galena
policy { ..std.policy, admit_attested: [vivado] }
require fmax_met: timing.slack(sys) >= 0ns evidence derived vendor.pnr(top);
```
- Why better: An attested result is evidence no lithos checker rechecks; admitting it is a written policy decision per tool, never a default.
- Test stanza (`conformance/lithos/P00206_adapter_tool_unlisted__galena/expect.toml`):
```toml
schema = 1
code = "P00206"
slug = "adapter_tool_unlisted"
emitter = "producer"
stage = 0
emitter_stage = 8
[[refuse]]
at = "src/main.gln:1:24"
message_contains = ["vivado", "admit_attested"]
witness = {}
[accept]
allow = []
```

### A97. `G30202 pulse_spacing_unsafe`
- Bug class: A toggle synchronizer fed by pulses whose spacing nobody proves, so two close pulses merge into one.
- Evidence: (no mined commit; rule from 6.7, `pulse_sync` row)
- Naive galena (`refuse/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group);   // spacing of a port input is not provable
}
```
- Fixtures: the fabric fixture (`sys` 100MHz, `cap` 200MHz, reset group `all_rst`).
- Expected: `G30202 pulse_spacing_unsafe`, layer galena stage 3 (synchronizers), emitter `galena`, at `src/main.gln:2:14`.
- Correct galena (`accept/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // k_min = ceil(2 x 10.0005ns / 4.99975ns) = 5
}
```
- Why better: The spacing a toggle synchronizer needs is computed from both clock bands; it is proved from the source logic or exported as `min_gap` with a named prover (here unproved in isolation, hence the `allow`), never assumed.
- Test stanza (`conformance/galena/G30202_pulse_spacing_unsafe/expect.toml`):
```toml
schema = 1
code = "G30202"
slug = "pulse_spacing_unsafe"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:14"
message_contains = ["kick", "k_min", "min_gap"]
witness = { k_min = "5" }
[accept]
allow = ["R26301"]
```

### A98. `G10001 construct_outside_tier`
- Bug class: A construct of a later tier (an `inout` interface field, v1) written in a design built at v0.
- Evidence: (no mined commit; rule from 6.15 and 6.10)
- Naive galena (`refuse/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    sda: inout bool { io_standard: .lvcmos33 },                // inout fields are v1
} source "i2c_probe ICD r1";
```
- Expected: `G10001 construct_outside_tier`, layer galena stage 1 (parse, tier gate), emitter `galena`, at `src/main.gln:3:10`.
- Correct galena (`accept/src/main.gln`):
```galena
carry interface: Interface role value {
    osc: in bool { io_standard: .lvcmos33, role: .clock } source "100MHz oscillator, 50ppm",
    sda_in: in bool { io_standard: .lvcmos33 } source "SDA receive, board open-drain buffer",
    sda_pull: out bool { io_standard: .lvcmos33 } source "SDA pull-low enable, board open-drain buffer",
} source "i2c_probe ICD r1";
```
- Why better: A construct is refused at parse with its tier named, never compiled with guessed semantics; the v0 design states the two directions the board buffer provides.
- Test stanza (`conformance/galena/G10001_construct_outside_tier/expect.toml`):
```toml
schema = 1
code = "G10001"
slug = "construct_outside_tier"
emitter = "galena"
stage = 1
[[refuse]]
at = "src/main.gln:3:10"
message_contains = ["inout", "v1", "v0"]
witness = { tier = "v1" }
[accept]
allow = []
```

### A99. `G20501 port_unbound`
- Rule: every input port of an `inst` is bound by name (6.3). Refuse (`refuse/src/main.gln`): `inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: board.hb);` (no `clear:`). Accept: add `clear: false`.
- Test stanza (`conformance/galena/G20501_port_unbound/expect.toml`):
```toml
schema = 1
code = "G20501"
slug = "port_unbound"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:1"
message_contains = ["clear", "wd"]
witness = {}
[accept]
allow = []
```

### A100. `G20502 elab_arg_missing`
- Rule: an elaboration parameter with no inference rule needs an argument (6.3). Refuse: `inst u = std.uart(tx: board.tx, rx: board.rx) on sys;` (no `baud:`). Accept: `std.uart#(baud: 115_200)(..)`.
- Test stanza (`conformance/galena/G20502_elab_arg_missing/expect.toml`):
```toml
schema = 1
code = "G20502"
slug = "elab_arg_missing"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:1"
message_contains = ["baud"]
witness = {}
[accept]
allow = []
```

### A101. `G20503 binding_positional`
- Rule: ports are bound by name; only a crossing primitive's first data argument is positional (6.3, 6.7). Refuse: `inst e = std.quadrature#(shift: 2)(board.enc_a, board.enc_b) on sys;`. Accept: `(a: board.enc_a, b: board.enc_b)`.
- Test stanza (`conformance/galena/G20503_binding_positional/expect.toml`):
```toml
schema = 1
code = "G20503"
slug = "binding_positional"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:36"
message_contains = ["a:"]
witness = {}
[accept]
allow = []
```

### A102. `G20504 binding_duplicate`
- Rule: a port is bound once (6.3). Refuse: `inst e = std.quadrature#(shift: 2)(a: board.enc_a, a: board.enc_b, b: board.enc_b) on sys;`. Accept: remove the second `a:`.
- Test stanza (`conformance/galena/G20504_binding_duplicate/expect.toml`):
```toml
schema = 1
code = "G20504"
slug = "binding_duplicate"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:55"
message_contains = ["a", "twice"]
witness = {}
[accept]
allow = []
```

### A103. `G30203 sync_source_unregistered`
- Rule: the source of `ff_sync` is a register output (6.7). Refuse (in `module m(a: bool, b: bool, y: out bool at cap) on sys`): `let y_c = ff_sync#(stages: 2, dst: cap)(a and b, init: false, reset: dst);`. Accept: `state ab: bool = false; ab = a and b;` and cross `ab`.
- Test stanza (`conformance/galena/G30203_sync_source_unregistered/expect.toml`):
```toml
schema = 1
code = "G30203"
slug = "sync_source_unregistered"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:45"
message_contains = ["a and b", "state"]
witness = {}
[accept]
allow = []
```

### A104. `G30204 sync_hold_short`
- Rule: a level crossing to a domain that does not sample at least twice as fast is held `k_hold` source cycles (6.7). Refuse (source `cap` 200MHz, destination `sys` 100MHz, `flag` a one-cycle `state` pulse at `cap`): `let f = ff_sync#(stages: 2, dst: sys)(flag, init: false, reset: dst);` (`k_hold = 4`). Accept: `pulse_sync#(stages: 2, dst: sys)(flag, reset: group)`.
- Test stanza (`conformance/galena/G30204_sync_hold_short/expect.toml`):
```toml
schema = 1
code = "G30204"
slug = "sync_hold_short"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:13"
message_contains = ["k_hold", "4"]
witness = { k_hold = 4 }
[accept]
allow = []
```

### A105. `G30205 gray_not_single_step`
- Rule: a `gray_sync` input only steps (6.7). Refuse: `state p: gray<4> = gray.encode(0); p = gray.encode(wr + burst);` then `gray_sync#(stages: 2, dst: cap)(p, reset: dst)`. Accept: `p = p.next();` under the write strobe.
- Test stanza (`conformance/galena/G30205_gray_not_single_step/expect.toml`):
```toml
schema = 1
code = "G30205"
slug = "gray_not_single_step"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:3:13"
message_contains = ["gray.encode", ".next()"]
witness = {}
[accept]
allow = []
```

### A106. `G30206 sync_reconvergence`
- Rule: synchronized bits of one source domain do not meet in one expression (6.7). Refuse (`s0`, `s1` states at `cap`): `let both = ff_sync#(stages: 2, dst: sys)(s0, init: false, reset: dst) and ff_sync#(stages: 2, dst: sys)(s1, init: false, reset: dst);`. Accept: one `handshake` carrying the pair.
- Test stanza (`conformance/galena/G30206_sync_reconvergence/expect.toml`) (the waiver form `allow = ["sync_reconvergence"]` is a second accept variant):
```toml
schema = 1
code = "G30206"
slug = "sync_reconvergence"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:2:16"
message_contains = ["s0", "s1", "cap"]
witness = {}
[accept]
allow = []
```

### A107. `G40301 comb_cycle`
- Rule: no combinational cycle (6.3). Refuse: `module t(led: out bool) on sys { let a = not b; let b = a; led = a; }`. Accept: `state b: bool = false; b = not b; led = b;`.
- Test stanza (`conformance/galena/G40301_comb_cycle/expect.toml`):
```toml
schema = 1
code = "G40301"
slug = "comb_cycle"
emitter = "galena"
stage = 4
[[refuse]]
at = "src/main.gln:1:34"
message_contains = ["a", "b", "state"]
witness = {}
[accept]
allow = []
```

### A108. `G40302 comb_path_unassigned`
- Rule: a `wire` or `out` port is assigned on every path and before it is read (6.3). Refuse: `module t(go: bool, led: out bool) on sys { wire x: bool; x = not x; if go { led = x; } }` (two sites: `x` read before assignment, at the read; `led` unassigned when `go` is false, at the port in the header, decision GA-60). Accept: `state x: bool = false; x = not x; led = go and x;`.
- Test stanza (`conformance/galena/G40302_comb_path_unassigned/expect.toml`):
```toml
schema = 1
code = "G40302"
slug = "comb_path_unassigned"
emitter = "galena"
stage = 4
[[refuse]]
at = "src/main.gln:1:62"
message_contains = ["x"]
witness = {}
[[refuse]]
code = "G40302"
slug = "comb_path_unassigned"
at = "src/main.gln:1:20"
message_contains = ["led"]
witness = {}
[accept]
allow = []
```

### A109. `G70109 model_reads_impl`
- Rule: an action, a model guard or a regmap `commit at` reads no signal that depends on impl state (6.4). Refuse (line 1 `module dly(d: bool, q: out bool) on sys { state s: bool = false; s = d; q = s; }`, line 2): `module t(bus: Apb3, go: bool, y: out bool) on sys side controller { regmap regs on bus { k: u8 rw; } model { state c: u8 = 0; action a when u.q { c = regs.k; } } impl refines model map { c = r } { state st: u2 = 0; state r: u8 = 0; inst u = dly(d: st == 3); st +%= 1; if u.q { r = regs.k; } y = u.q; } }`. Accept: the same with `inst u = dly(d: go);` (a port input has a model source).
- Test stanza (`conformance/galena/G70109_model_reads_impl/expect.toml`):
```toml
schema = 1
code = "G70109"
slug = "model_reads_impl"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:2:141"
message_contains = ["u.q", "st"]
witness = {}
[accept]
allow = []
```

### A110. `G70303 state_runs_while_off`
- Rule: every `state` of a duty cone holds its reset value while the bridge is off (6.11.1.5). Refuse: the release half of the [6.11.2](../6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (line 1 through line 177) with `acc_d = 0.0; ` deleted from the second line of its hold branch (line 95). Accept: the release half as printed.
- Test stanza (`conformance/galena/G70303_state_runs_while_off/expect.toml`) (the refuse span is the declaration of `acc_d`):
```toml
schema = 1
code = "G70303"
slug = "state_runs_while_off"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:75:15"
message_contains = ["acc_d", "enable", "wd.trip"]
witness = {}
[accept]
allow = []
```

### A111. `G30111 shared_second_writer`
- Rule: a `shared` register has one writer (6.3). Refuse (fabric fixture; `a`, `b`, `c`, `d` std UART links): line 1 `shared dropped: u16 sat = 0;`, line 2 `a.send -> q1: fifo#(depth: 4) on_full drop(count: dropped) -> b.recv;`, line 3 `c.send -> q2: fifo#(depth: 4) on_full drop(count: dropped) -> d.recv;`. Accept: line 3 counts into a second `shared dropped_q2: u16 sat = 0;`.
- Test stanza (`conformance/galena/G30111_shared_second_writer/expect.toml`):
```toml
schema = 1
code = "G30111"
slug = "shared_second_writer"
emitter = "galena"
stage = 3
[[refuse]]
at = "src/main.gln:3:51"
message_contains = ["dropped", "writer"]
witness = {}
[accept]
allow = []
```

### A112. `G60202 on_full_policy_missing`
- Rule: under `transfer.on_full: explicit` every bounded buffer names its policy (6.3). Refuse: line 1 `policy { ..std.policy, transfer.on_full: explicit }`, line 2 `a.send -> q: fifo#(depth: 64) -> b.recv;`. Accept: line 2 `a.send -> q: fifo#(depth: 64) on_full block -> b.recv;`.
- Test stanza (`conformance/galena/G60202_on_full_policy_missing/expect.toml`):
```toml
schema = 1
code = "G60202"
slug = "on_full_policy_missing"
emitter = "galena"
stage = 6
[[refuse]]
at = "src/main.gln:2:14"
message_contains = ["q", "on_full"]
witness = {}
[accept]
allow = []
```

### A113. `G22304 adc_sequential_sampling`
- Rule: `std.spi_adc` reads a simultaneous-sampling part only (6.11.1.6). Refuse: the release half of 6.11.2 as printed with `refuse/carries/cuprite_esc_f_r1_board_netlist.json` whose `adc0` facet has `sampling: .sequential`. Accept: the same source with the facet at `sampling: .simultaneous`.
- Test stanza (`conformance/galena/G22304_adc_sequential_sampling/expect.toml`):
```toml
schema = 1
code = "G22304"
slug = "adc_sequential_sampling"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:66:41"
message_contains = ["adc0", "sequential"]
witness = {}
[accept]
allow = []
```

### A114. `G20302 param_domain_unchecked`
- Bug class: A parameter domain too large to enumerate whose body the interval engine cannot check, so a corner of the domain is never checked.
- Evidence: (no mined commit; rule from 6.2, Parameter domains, and CANON K80 clause 17; decision N14-L53).
- Naive galena (`refuse/src/main.gln`):
```galena
module pick#(n: pos where n in 1..=2_000_000)(lanes: [n]u8, q: out u8) on sys {
    q = lanes[(n * n) % 97];                  // an index in 0..=96; out of range for some n below 97
}
```
- Expected: `G20302 param_domain_unchecked`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:14`.
- Correct galena (`accept/src/main.gln`):
```galena
module pick#(n: pos where n in 97..=2_000_000)(lanes: [n]u8, q: out u8) on sys {
    q = lanes[(n * n) % 97];                  // index in 0..=96, below every n of the domain
}
```
- Why better: The 2_000_000 values exceed `elab_steps` (std 1_000_000), so the body is checked by the interval engine; with `n` from 1 it cannot show the index is below `n`, and the build says so instead of checking the first million values and passing the rest. From 97 the interval `0..=96` is below every `n`, so the engine closes it.
- Test stanza (`conformance/galena/G20302_param_domain_unchecked/expect.toml`):
```toml
schema = 1
code = "G20302"
slug = "param_domain_unchecked"
emitter = "galena"
stage = 2
[[refuse]]
at = "src/main.gln:1:14"
message_contains = ["n", "elab_steps"]
witness = { values = "2000000", elab_steps = "1000000" }
[accept]
allow = []
```

### A115. `G80103 impl_flow_failed`
- Rule: an engine of the flow that exits nonzero ends the build and leaves no `impl_result` (6.7, 6.9). Refuse (the fabric fixture): a top whose one `state` is a shift register from an input pin to an output pin holding twice the flip-flops the fixture part's `utilization` table lists as available, under a `budget` that admits it, so nextpnr stops with a fatal error (exit 125). Accept: the same register at 64 bits.
- Fixtures: the fabric fixture; check verb `gln build` (the case runs the pinned flow of the kit version).
- Test stanza (`conformance/galena/G80103_impl_flow_failed/expect.toml`):
```toml
schema = 1
code = "G80103"
slug = "impl_flow_failed"
emitter = "galena"
stage = 8
[[refuse]]
at = "src/main.gln:1:8"
message_contains = ["nextpnr", "125"]
witness = { engine = "nextpnr", exit = "125" }
[accept]
allow = []
```

### A116. `G70110 device_model_guard_overlap`
- Bug class: A device contract with two register actions that can fire in the same step, so the twin and the firmware checker pick one by declaration order while the hardware does something else.
- Evidence: (no mined commit; rule from 6.4, Vector observables and device-model guards, decision N14-M223)
- Fixtures: none. The module has a regmap and a model, so its model actions leave as the `device_model` carry (6.8, Carries and the firmware view); the case assumes that no further export line is needed (6.10 prints no `carry device_model = ..` spelling).
- Naive galena (`refuse/src/main.gln`):
```galena
module ctr(bus: Apb3, y: out u8) on sys side controller {
    regmap regs on bus { go: bool rw; clr: bool rw; }
    model {
        state n: u8 = 0;
        action inc when regs.go { n = n +% 1; }
        action zero when regs.clr { n = 0; }    // enabled together with inc when go and clr are both set
    }
    impl refines model map { n = c } { state c: u8 = 0; if regs.clr { c = 0; } else if regs.go { c +%= 1; } y = c; }
}
```
- Expected: `G70110 device_model_guard_overlap`, layer galena stage 7 (intent), emitter `galena`, at `src/main.gln:6:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module ctr(bus: Apb3, y: out u8) on sys side controller {
    regmap regs on bus { go: bool rw; clr: bool rw; }
    model {
        state n: u8 = 0;
        action inc when regs.go and not regs.clr { n = n +% 1; }
        action zero when regs.clr { n = 0; }    // clear wins, as in the impl
    }
    impl refines model map { n = c } { state c: u8 = 0; if regs.clr { c = 0; } else if regs.go { c +%= 1; } y = c; }
}
```
- Why better: The exported contract states which action wins, so the quartzite twin and the register-sequence check read the priority the logic implements instead of the order the actions were typed in.
- Test stanza (`conformance/galena/G70110_device_model_guard_overlap/expect.toml`):
```toml
schema = 1
code = "G70110"
slug = "device_model_guard_overlap"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:6:9"
message_contains = ["inc", "zero"]
witness = {}
[accept]
allow = []
```

### A117. `G70111 regfield_range_multiword`
- Bug class: A saturating range on a register wider than the bus word, which a word-at-a-time write cannot apply coherently (one half lands before the other is checked).
- Evidence: (no mined commit; rule from 6.8, Range on a multi-word field, decision N14-M228)
- Fixtures: none.
- Naive galena (`refuse/src/main.gln`):
```galena
module lim(bus: Apb3, y: out u64) on sys {
    regmap regs on bus { limit: u64 rw = 0 in 0..=1_000_000; }   // 64 bits on a 32-bit Apb3 word
    y = regs.limit;
}
```
- Expected: `G70111 regfield_range_multiword`, layer galena stage 7 (register map), emitter `galena`, at `src/main.gln:2:26`.
- Correct galena (`accept/src/main.gln`):
```galena
module lim(bus: Apb3, y: out u32) on sys {
    regmap regs on bus { limit: u32 rw = 0 in 0..=1_000_000; }   // one bus word
    y = regs.limit;
}
```
- Why better: A range is applied to the stored value after the byte-lane merge of one write (6.8); a field split over two words has no single write to apply it to, so the build refuses the range instead of clamping a torn value.
- Test stanza (`conformance/galena/G70111_regfield_range_multiword/expect.toml`):
```toml
schema = 1
code = "G70111"
slug = "regfield_range_multiword"
emitter = "galena"
stage = 7
[[refuse]]
at = "src/main.gln:2:26"
message_contains = ["limit", "in 0..=1_000_000"]
witness = {}
[accept]
allow = []
```
