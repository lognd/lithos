# 6.11 A complete program

Status: current

Up: [galena, chapter 6](README.md) | Prev: [6.10 Imports and exports](6_10_imports_and_exports.md) | Next: [6.12 Bugs it prevents](6_12_bugs_it_prevents.md)

This section has four parts. 6.11.1 defines std modules for control designs, among them every one the 6.11.2 example uses (each a std package module with a `model`, versioned with galena and the target kit; 6.15 lists every v0 std module, `std.fifo` and `std.async_fifo` among them). 6.11.2 is the complete program: a d/q current loop for a BLDC drive in fabric on the cuprite board `esc_f`, with its release half (v0) and its FPGA-HIL rig half (`profile test_rig`). 6.11.3 lists what the compiler does with it, and 6.11.4 what each line buys. A smaller program with a software face (one PWM channel, its `model`, its tests and the counterexample its first simulation prints) is the rationale card in [6.12](6_12_bugs_it_prevents.md#rationale-card-firmware-disable-ignored-while-the-block-runs).

## 6.11.1 Std modules for control designs

Every module below synchronizes its own `data` inputs (every `data` input is `at async(<field>)`, 6.10) with `ff_sync#(stages: s_sync)` into its instance domain `d`, `s_sync = 2` in v0, and lists those synchronizers in the build report Crossings section. Each states its contract as `model` invariants, proved by bounded model checking at the stated depth in v0 and by k-induction at v0.5 (6.9 Formal grades; the outcome is a checker outcome on the `Refines@2` row, graded per CANON K9 and the K5 min-grade rule: `exact` only via the K9 proof rule, else `estimated`). Each std invariant carries its own depth and, where its horizon is a long count, its reduced parameter (6.9 Formal grades). A `Proof@1` that reads a std published constant (`t_dead_ctl`, `wd.t_trip`, `pwm.period`) lists that module's `Refines@2` row in `via`, so the row it proves grades `estimated` in v0 by the K5 min-grade rule even though its arithmetic is re-derived by the kernel. In the port lists below, `name:` with no value names a port or parameter (a signature, not source); a port without `out` is an input, as everywhere in galena.

| Module | Tier | Purpose |
|---|---|---|
| `std.Enable` | v0 | `enum Enable { .disabled, .enabled }`, the type of the bridge `enable` field (6.11.1.4) |
| `std.carrier` | v0 | the PWM carrier: counter plus `valley` and `peak` events, frequency and alignment read from cuprite `power_modes` |
| `std.sampler` | v0 | the ADC trigger instant and the step-done event; galena's prover role for the CANON K2 window row and CU-B2 row 1 |
| `std.half_bridge` | v0 | one half-bridge leg: dead time, kill, enable, registered outputs; galena's prover role for the CANON K6b `dead_time` row |
| `std.heartbeat_watchdog` | v0 | the CANON K37 beat counter |
| `std.spi_adc` | v0 | master for an off-chip SPI ADC described by a cuprite `adc` facet |
| `std.quadrature` | v0 | incremental encoder decoder to a binary angle `turn<n>` |
| `std.sincos` | v0 | sine and cosine of a binary angle by table lookup, one cycle (6.11.1.11) |
| `std.uart`, `std.uart_regbridge` | v0 | byte-stream UART and a register bridge over it (6.11.1.8) |
| `std.capture` | v0.5 | edge timestamping in a fast domain (6.11.1.9) |
| `std.emul.*` (`ads_spi`, `quadrature`, `hall`, `sigma_delta`) | v1 | synthesizable sensor emulators for `profile test_rig` (6.11.1.10) |

Std ships no AXI, AXI-Lite, Wishbone, SPI-slave or I2C block; a `memmap` is placed on `Apb3`, and another bus is a user `proto` with its own model (6.5).

### 6.11.1.1 `std.carrier`

```galena
inst pwm = std.carrier#(mode: modes.drive)();    // modes: `use cuprite:<board>@<rev>.power_modes as modes;`
// () binds no input; the outputs are read as members: pwm.valley, pwm.peak: out event<d>; pwm.count: out u<w> at d; pwm.period: Band<s> (compile-time constant)
```
- `mode:` names a cuprite `drive(f_pwm, align)` power mode; the carrier reads `f_pwm` and `align` through the `power_modes` carry (CANON K2, K4) and never restates them, so the K2 window proof and the K37 `t_carrier = 1 / f_pwm` term read the same number the board declares. `align: .center` counts up and down (one `valley` and one `peak` per period); `align: .edge` counts up and wraps (`valley` at the wrap, no `peak`).
- The counter width and the terminal count are derived from `n = ((1 / f_pwm) / k_align).cycles_in(d, .down)` (`k_align` 2 for `.center`, 1 for `.edge`): the period is `k_align * n` cycles of `d`, so it never exceeds `1 / f_pwm` at the slowest clock, and `count_max` is `n` for `.center` (up from 0 to `n` and back) and `n - 1` for `.edge`. The realised period band `pwm.period` is printed in the build report Derived sizes row and is the period every galena proof reads (`pwm.period.lo` in the K2 window, its demanding end; galena's window inequality is CANON K2's with `1 / (k_align f_pwm)` replaced by `pwm.period.lo / k_align`, never longer, so a galena `proved` implies the K2 row, and the kernel re-derives galena's form). In a block build (6.15, Block export), which has no board, `f_pwm:` and `align:` are written in place of `mode:`; in a design with a board they are `G90109 block_kit_param` (only the block kit admits them; write `mode:`).
- `valley` and `peak` are `event<d>` outputs (6.3, event ports: an event is produced only by a module that declares it as `out event<d>`).

### 6.11.1.2 `std.sampler`

```galena
inst loop = std.sampler#(carrier: pwm, lead: 0s)(done: st == .clamp);
// loop.sample: out event<d> (the ADC trigger instant); loop.step_done: out event<d>
```
- Parameters: `carrier:` the `std.carrier` instance whose valley the loop is locked to; `lead:` a time (`Band<s>` or a quantity), how long before the valley the trigger fires. `sample` fires `n = lead.cycles_in(d, .up)` cycles before the valley count. galena exports `Register@1` `board.t_after_valley` as the signed time from the valley to the trigger, `-(n * d.period.hi) ..= -(n * d.period.lo)` (`computed_from: [cuprite:<board>@<rev>.board_netlist]`, the period band being the oscillator's, 6.10; CANON K1, K2, K36): the trigger is the hold instant of a sample-and-hold ADC (the end of its acquisition window), so a window that ends `lead` before the valley exports a negative value and the K2 start inequality demands that much more settle time. `lead: 0s` (6.11.2) fires at the valley and exports `0s`. Whether a negative value is accepted is the K2 row's rule (CANON K2); galena never clamps or rewrites the value.
- Port: `done: bool` (an input, at `d`): the consuming logic holds it true for one cycle in the last cycle of its step. `step_done` fires one cycle after each cycle in which `done` is true (it is `done` registered), so it has a hardware source and is not the event that starts the step: the step starts when its input arrives (in 6.11.2, when `adc.sample` is valid). `step_done` is the `at` event of the module's `map` (6.4, Latency). It is impl-only (its source `done` is bound to impl state), so no model action, model guard or regmap `commit at` reads it (`G70109 model_reads_impl`); the loop's setpoint and gain groups commit at `sample`, whose source is the carrier and which does not depend on `done`, so a model-only run (`twin(model)`, the firmware twin) commits them too. A step that has not asserted `done` before the next `sample` is counted in the event `loop.overrun: out event<d>`, which fires in the cycle of that `sample`, never silent; an `overrun` while the consuming logic holds (6.11.1.5) is the design's to mask, as 6.11.2 does; the `loop_latency` printed in the build report (6.9) is the measured `sample` to `step_done` interval.
- The sampler states no window formula and emits no galena obligation of its own; the window is the CANON K2 row below.
- Window (CANON K2): when PWM is RTL (CANON K6a) galena is the prover of the K2 `duty_max` row of each chain with a window row (refutation `C53701 current_sampled_early`, cuprite 7.5, H1). The proof enforces the duty clamp `duty_max` through the authored range of the register that bounds every `duty:` input (`duty_lim` in 6.11.2; `computed_from: []`; `duty_max` is not a v carry and is related to `duty_max_allowed` only by the returned proof, CANON K2, K36), the trigger offset `board.t_after_valley` and `board.<bridge>.t_dead_ctl` of the chain's bridge, plus `board.<chain>.t_sample` only when the ADC is RTL (ADC owner, CANON K2, K4; written by galena, 6.11.1.6). An MCU ADC under RTL PWM has no window row and no `t_sample` carry (CANON K2, K4 footnote), so galena never reads a quartzite `t_sample`; the one cross-owner read is the K4 galena -> quartzite edge. `std.sampler` is legal only when PWM is RTL; with an MCU-timer PWM an RTL ADC samples on the MCU trigger input and galena writes no `t_after_valley` (CANON K2). Refutation is `C53701 current_sampled_early`; there is no second galena code, and the row's absence is `C53724 settle_window_unproved` from the kernel ledger join (CANON K2, K3). The trigger-to-sample delay term is cited from the chain (`board.i_a.terms.trigger_delay`) and retires as cuprite 7.5 states.
- Panic path (CANON K37): when PWM is RTL galena proves CU-B2 row 1 `hard_fault`. The bridge module's `std.heartbeat_watchdog` (6.11.1.4) counts beats on the heartbeat net (transitions away from the pulled level, read through its pin binding; its `beat` input is the module's one `bool` input port marked `{ role: .heartbeat }`, which the `interface` carry records as `role: heartbeat`, CANON K37; two or more such ports is `G70309 heartbeat_ports`, a counter on any other signal is `G70310 beat_source`; zero ports is the `no_watchdog_line` path below), trips sticky at `t_wd` cycles, forcing the outputs to `off` (`kill`) and returning both `enable` registers (holding and active, `reset_on`, 6.8) to `.disabled` until a bus write `enable := .enabled` that arrives after the trip is committed, and returns proof `panic_path`: row 1 enters through `proves`; `Proof@1.inputs` names CU-B2 row 2, whose two bounds it reads, and the instance's own facts enter through the stage's source. With `wd.t_trip` the instance's trip-latency band the proof checks `t_hb_max + wd.t_trip.hi + 1 / f_pwm <= t_bridge_off_max`, `wd.t_trip.lo > t_hb_max` and `wd.t_trip.hi < t_hb_hold_off`; a failed inequality is `C53807 panic_path_slow`; it reads no quartzite proof and no quartzite value. When row 2 is not due (CANON K37; a fabric-only controller; galena sees row 2 only through `Proof@1.inputs`) the proof is recorded `outcome: unproved: no_watchdog_line` and `C53808 panic_path_unproved` prints it (CANON K37).

### 6.11.1.3 `std.half_bridge`

```galena
inst ph_a = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: duty[0], kill: wd.trip, enable: regs.enable == .enabled);
// ph_a.hi, ph_a.lo: out bool at d (registered; bound to the leg's gate nets)
```
- Parameters: `carrier:` the `std.carrier` instance whose valley loads `duty` (6.2, Parameter kinds), `dead_time:`, `off_level:`. Ports: `duty: fixed<u16, frac: 16>`, `kill: bool` (forces both outputs to `off_level` within 1 cycle and holds them while asserted; bound to the module's `std.heartbeat_watchdog` `trip`, 6.11.1.4), `enable: bool` (required; while false both outputs are at `off_level`). Outputs `hi`, `lo` are registers, so they meet the registered-output rule (`G50401 output_unregistered`, 6.10); they are the kit's asynchronous-clear flop (kit fact `async_clear`, 6.7), cleared to `off_level` by the asynchronous-assert output of the domain's `reset_sync`, so a reset turns the leg off with no clock edge (6.3, Reset style). This is the one asynchronous clear in v0 and it is not authorable.
- `duty` is consumed periodically (the port attribute `{ consumes: .periodic }`): a regmap field in its fan-in without `commit at` is `T20202 commit_point_missing` (6.8).
- `off_level:` is a binding to the cuprite gate net's `off:` level read through the pin binding (CANON K4 footnote), not an authored level; a literal that differs from the net's `off:` is `G70301 safe_off_unproved`.
- Model invariants (BMC depth in v0, k-induction at v0.5): no shoot-through (`hi` and `lo` never both on); dead time `>= dead_time.cycles_in(d, .up)` cycles between one output's off edge and the other's on edge; `kill` dominates within 1 cycle; `outputs == off_level while (kill or not enable or in reset)` (the one `G70301 safe_off_unproved` off-proof; `kill` and `enable` act on a clock edge, so that part holds while the domain clock runs: the proof lists the premise `clock_present(<clock net>)` (6.3, Reset style), and `in reset` holds without a clock through the asynchronous clear); `active_changes_only_at(carrier.valley)` for `duty` (the commit semantics of 6.8).
- Dead-time obligation: the CANON K6b `dead_time` row (cuprite 7.3, Bridges and the dead-time row; 7.5, H9), one row per bridge (cuprite 7.3, CU-B5). When PWM is RTL galena writes `Register@1` `board.<bridge>.t_dead_ctl` for each bridge it drives: `dead_time.cycles_in(d, .up)` cycles of `d` as a time band, widened at both ends by the kit constant `t_co_skew_max.hi` of the bridge's two gate outputs (`.lo` lowered and `.hi` raised; 6.7, Target kit), so the band is the gap at the pads, not at the flops; `computed_from: [cuprite:<board>@<rev>.board_netlist]` (6.10: a program literal and a kit constant over the oscillator band of `board_netlist`; CANON K1, K36), and the Path check holds the routed share of that skew under the constant on every build (6.9, row 6). galena proves each such row (proof edge CANON K4), reading `t_dead_drv` from `DriverConfig@1` (`board.<part>.driver_config`, its `Proof@1.inputs` entry) and the FET corner numbers, `pd_skew.hi` and `margin` from the row's `bounds` (`t_d_off_max`, `t_f_max`, `t_d_on_min`, `pd_skew_hi`, `margin`; CANON K8, cuprite 7.3, CU-B5), never assuming any of them and reading no FET facet. The proved inequality is `t_dead_ctl.lo + t_dead_drv.lo >= t_d_off_max + t_f_max - t_d_on_min + pd_skew_hi + margin`; refuted is `C53703 dead_time_short`; no `proved` or `refuted(..)` proof is `C53722 dead_time_unproved` (kernel ledger join, CANON K3).
- `t.cycles_in(d, .up)` is the smallest `n` with `n * d.period.lo >= t` (the time is covered at the fastest clock); `.down` is the largest `n` with `n * d.period.hi <= t` (6.7, `d.freq`, `d.period`).

### 6.11.1.4 `std.heartbeat_watchdog` (the CANON K37 counter)

```galena
inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
// wd.trip: out bool at d (sticky); wd.t_trip: Band<s> (compile-time constant)
```
- Parameters: `t_wd: nat` cycles of the instance domain `d`; `idle_level: .low | .high`, the net's pulled level, a binding to the cuprite net's pull read through the pin binding (CANON K4 footnote), as `std.half_bridge#(off_level:)` is; a literal that differs from the net's pull is `G70305 idle_level_literal`.
- Ports: `beat: bool` (synchronized with `ff_sync#(stages: s_sync)` into `d`; the port's declared domain is `async(<field>)` as every data input, 6.10), `clear: bool at d` (a one-cycle pulse; the bridge module drives it from its regmap `enable` field's `.wr` strobe when the written value is `.enabled`; `.wr.data` is the value the 6.8 `.wr` strobe carries), `trip: out bool at d`.
- Behaviour (proved by the std model's invariants): a beat is a synchronized transition away from `idle_level`; a beat resets the counter to 0; the counter increments every cycle; when it reaches `t_wd`, `trip` asserts and stays asserted (sticky) until a `clear` pulse arrives while the counter is below `t_wd`; on domain reset the counter is 0 and `trip` is asserted, so a `clear` in the first `t_wd` cycles after reset is honoured without a beat (the bridge starts tripped, so `enable` must be written after every reset). `trip` is a level; a `reset_on <wd>.trip` acts in the cycle it rises (6.8), so the re-arm write, which arrives while `trip` is still high and is itself the `clear` pulse, is honoured.
- Published constant: `wd.t_trip = ((t_wd - 1) * d.period.lo) ..= ((t_wd + s_sync + 1) * d.period.hi)`: the interval from the last beat at the pin to the trip, lower end at the fastest clock with the sampling quantum subtracted, upper end at the slowest clock with the synchronizer and the sampling quantum added.
- The CANON K37 inequalities read it: `t_hb_max + wd.t_trip.hi + t_carrier <= t_bridge_off_max`; `wd.t_trip.lo > t_hb_max`; `wd.t_trip.hi < t_hb_hold_off`.
- `t_wd` is a program literal (a std module parameter), not a `regmap` literal and not a carry; `computed_from` does not apply.
- Enable field: a bridge whose PWM is RTL has, in the regmap of the module that drives it, `enable: Enable rw = .disabled commit at <carrier event> reset_on <wd>.trip;` (`std.Enable`); the field's `.wr` strobe with written value `.enabled` drives `wd.clear`, and `enable == .enabled` drives every `std.half_bridge` `enable:` of the module. A module driving a pin-bound power-stage output without such a field is `G70306 enable_field_missing`, and one whose `enable` is not `reset_on` its watchdog's trip is `G70307 enable_not_reset_on_trip` (6.10). Duty 0 is not an off state.
- Interface role: the `interface` role list is `clock`, `reset`, `data` or `heartbeat` (default `data`, 6.10); `heartbeat` is a `data` input that feeds the module's `std.heartbeat_watchdog`, at most one per module; the `interface` carry (`Interface@1`, fields `{name, dir, width, role, io_standard, drive}`, CANON K8, as 6.10 lists them) records it as `role: heartbeat`, which is how cuprite finds the beat net (CANON K37).
- Tier: v0. A fabric-internal panic mechanism for a controller with no MCU (`std.heartbeat_watchdog` fed by a fabric watchdog on `step_done` plus a fault line) is v0.5; in v0 such a controller takes the `no_watchdog_line` path (6.11.1.2).

### 6.11.1.5 Trip reset of the duty cone

`G70302 trip_reset_missing`: a committed regmap field or a `model` `state` in the dataflow cone of a `std.half_bridge` `duty:` input that does not name that bridge's `std.heartbeat_watchdog` `trip` in its `reset_on` list. The trip returns every such register to its reset value. The cone is the transitive fan-in of `duty:` inside the module through combinational logic, registers, committed fields and `model` state; it stops at module input ports, `ro` fields and every `inst`, so a `state`, FIFO or `handshake` upstream of the bridge module's input ports, and a committed field that reaches `duty:` only through an `inst`, are checked by neither code. Setpoints, gains and limits in the cone are reset too; the firmware rewrites them before it writes `enable := .enabled`. The fix-it names the field or state and the event.

`G70303 state_runs_while_off`: a `state` (model or impl) in that cone whose value after an edge at which the off condition held is not its reset value. The off condition is `<wd>.trip or <regs>.enable != .enabled` for the bridge's watchdog and enable field (6.8, Power-stage enable). Committed fields are exempt (the firmware writes setpoints and gains while the bridge is off, before it writes `enable := .enabled`); a `state` is not, because an integrator or a duty register that runs while the legs are killed winds up and the first live period would apply it. It is checked on the module's next-state function from an arbitrary state, one step with no reachability (a total check, like the `trig.err` enumeration of 6.11.1.11, so it is never `unproved: bound_k`): a state and inputs with the off condition true after which a cone `state` is not its reset value are the witness, and a witness is the refusal. For this check the cone walk enters an `inst` of a user module (its `state`s are cone states, held through an input of that module bound to the off condition, and `G70302 trip_reset_missing` does not enter it, so its committed fields are checked by neither code; a module wrapped without a model, 6.4, is a leaf whose outputs enter the cone as inputs, so its state is checked by neither code, and the build report lists it as `duty_cone_unchecked`, which a release build refuses as `G70311 duty_cone_leaf_unchecked` (6.9, Refinement; decision GA-67)); a FIFO or `handshake` however written (an `inst` of `std.fifo` or `std.async_fifo`, an arrow node `fifo#(..)` or `async_fifo#(..)`, or a `let`-bound `async_fifo#(..)` or `handshake#(..)`, 6.3, 6.7) is walked like one (its storage is a cone state with no hold input, so it is refused in the cone); an `ff_sync#`, `pulse_sync#` or `gray_sync#` is a leaf whose output enters the cone as an input, and the commit `handshake` a committed field derives (6.8) is exempt with that field; an `inst` of any other std module is a leaf whose outputs enter the cone as inputs. `std.carrier`, `std.sampler`, `std.spi_adc`, `std.quadrature`, `std.sincos` and `std.heartbeat_watchdog` are leaves because their state measures the plant or time, not the command, and must keep running while the bridge is off. The fix-it adds the state to the module's hold branch (`if <off> { s = <reset value>; }` after every other assignment to the states it names in the impl body, `action hold when <off> { .. }` first in the model; 6.11.2); a FIFO or `handshake` has no hold, so its fix-it is to remove it from the cone (one moved upstream of the module's input ports is checked by neither code).

### 6.11.1.6 `std.spi_adc` (an off-chip ADC mastered from fabric)

```galena
inst adc = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(sck: adc_sck, cs_n: adc_cs_n, mosi: adc_mosi, miso: adc_miso, start: loop.sample);   // board: the imported board_netlist (6.10)
// adc.sample: out ?[N]fixed<i15, frac: 12> at d (15 bits, -4..=4-2^-12; 6.2) (N = facet channel count; valid for one cycle when all N frames of a conversion are in); adc.t_conv, adc.t_acq, adc.t_frame: Band<s>
```
- `facet:` names the cuprite part, through the imported `board_netlist` alias (`board.adc0`), whose `adc` facet (cuprite 7.3, Typed part facts, CU-F2, off-chip form) supplies `bits`, `channels`, `t_acq` (the acquisition window the part needs before conversion), `t_conv` (conversion time) and `spi { f_sck_max, mode, frame, t_co, t_su }` (`t_co`: the part's clock-to-data delay on its data output; `t_su`: data setup to its capturing edge) and `sampling: .simultaneous | .sequential` (whether all channels are held at one instant); a facet without a field this module reads leaves the check that reads it `unproved: missing_fact <part>.<field>`, never zero.
- `f_sck:` is the requested SCK rate; the module divides `d` by `2 * k` with `k = ceil(d.freq.hi / (2 * f_sck))`, so SCK never exceeds `f_sck` at the fastest clock; a requested `f_sck` above the facet's `f_sck_max.lo` is `G22303 spi_rate_exceeds_facet` (stage 2; the fix-it names `f_sck_max.lo`).
- The module masters one conversion per `start` pulse (an `event<d>`), drives `cs_n`, `sck` and `mosi` in the facet's SPI `mode`, samples `miso` at the capturing edge of the facet's `mode` (half an SCK period, `k` cycles, after the launching edge), read through `ff_sync` with the shift enable delayed `s_sync` cycles to match, so the synchronizer latency is absorbed, and publishes `sample`; this needs `k > s_sync` and `k * d.period.lo >= board.fpga.io.t_co.hi + t_rt.hi + t_co.hi + t_in.hi` (`board.fpga.io.t_co`: the FPGA part's pad clock-to-out for SCK, cuprite 7.3 `fpga` facet; `t_in`: the `miso` pad to the first `ff_sync` stage plus that flop's setup, the delay Path check row 3 lists, absent before place and route and then tagged `pre_layout` like `t_rt`; once an `impl_result` exists the inequality is re-read at stage 8 with that build's listed `t_in` (the same `G22303 spi_rate_exceeds_facet`, naming `t_in`), so a seed that moves the first stage far from the pad is refused, not assumed; `t_rt`: the board round trip, the `.hi` delay of `net.tf(fpga, adc0)` on `adc_sck` plus that of `net.tf(adc0, fpga)` on `adc_miso`, 6.10, Constraint derivation; zero before layout and tagged `pre_layout`), and an `f_sck` that breaks either is `G22303 spi_rate_exceeds_facet` too (the fix-it names the largest legal `f_sck`). With `sampling: .simultaneous` all N channels are held at one instant and read out one frame after another; `sampling: .sequential` is `G22304 adc_sequential_sampling` in v0, because one trigger cannot place N acquisitions in one K2 window; `sample` is valid when the last frame is in, and `adc.t_frame` is the published time from `start` to that cycle. A port named `cs_n` is a name, not a polarity: inside logic `true` means asserted (the part selected), and the pin level comes from the owner's declared polarity (6.2).
- Pins: `sck`, `cs_n` and `mosi` bind to module `out bool at d` ports and `miso` to a `bool at async(<port>)` input port; the design binds those ports to the board nets (cuprite 7.19, Variant `esc_f`: nets `adc_sck`, `adc_cs_n`, `adc_mosi`, `adc_miso` from `fpga` pins).
- `sample` is a valid-qualified static array `?[N]fixed<i15, frac: 12>` (6.2 arrays, `?T`), so a consumer cannot read a stale conversion as a fresh one; `vec<T, n>` arithmetic is v0.5, so v0 std ports carry arrays.
- `t_sample` export (CANON K2): the design writes `Register@1` `board.<chain>.t_sample` = the facet's `t_acq` for every chain whose `stage adc` names a channel of this part, `computed_from: [cuprite:<board>@<rev>.board_netlist]` (the facet of the part `board_netlist` names, 6.10).
- The rig stand-in `std.emul.ads_spi` is v1 (6.11.1.10).

### 6.11.1.7 `std.quadrature`

```galena
inst enc = std.quadrature#(shift: 2)(a: enc_a, b: enc_b);
// enc.theta: out turn<16> at d; enc.skips: out event<d>
```
- Decodes an incremental encoder at four edges per line. Each legal transition of the synchronized pair `(a, b)` moves `theta` by `2^shift` LSB of `turn<16>` in the direction the transition encodes, up when `a` leads `b` (the order `00, 10, 11, 01`) and down in the reverse order (`shift: nat where shift in 0..=15`); a 4096-line encoder gives 16384 edges per revolution, so `shift: 2` makes one revolution one full turn of `theta`.
- `theta` is a binary angle: it wraps by definition (6.2 `turn<n>`), so no `.wrap` is written and no count overflows. On domain reset `theta` is the zero angle; an absolute reference (index pulse, alignment) is the design's own logic: an offset register of type `dturn<16>` that firmware writes after alignment and the design adds to the angle it derives from `theta` (6.2; in 6.11.2 `theta_off` is the electrical zero, added to `enc.theta * 7`, reset to 0 by the trip and rewritten after re-alignment).
- A cycle in which both synchronized inputs change is not a legal quadrature transition: `theta` holds and `skips` fires. `skips` is a counted event, never silent; the design routes it to a status field or an interrupt (6.11.2 does both).
- Tier: v0. The decoder keeps the angle arithmetic inside std, so a v0 design never writes a `turn` constant.

### 6.11.1.8 `std.uart` and `std.uart_regbridge`

- Signature: `std.uart#(baud: nat)(tx: out bool, rx: bool, link: ..)`, `tx` and `rx` pin-bound fields of the `interface` carry (`rx` an `async(..)` pin, 6.10), `link` the byte-stream port whose faces `recv` (bytes received, offered by the module) and `send` (bytes to send, accepted by it) are `Stream<u8>` faces (`std.ports`, 6.5). Published constant `<inst>.baud_error`: the band of the relative baud error over the domain's frequency band (`std.periph.uart.baud_error`, lithos 4.7), read in a claim as `uart.baud_error.wc <= 2%`.
- `std.uart#(baud: n)` is domain-generic (it runs in the domain of its instance, 6.3), synchronizes `rx` internally with an `ff_sync` listed in its Crossings section, and names its byte-stream proto faces `recv` and `send` (the link port `uart.link`). The baud divider and its worst-case error over the oscillator tolerance are printed in the build report Derived sizes row.
- `std.uart_regbridge#(map: <memmap>)(link: <uart>.link)` runs in the domain of its instance; `bridge.regs.<memmap entry>` names the port group of one placed block, in that domain. A `regs` group used in another domain is `G30101 domain_crossing`: no crossing primitive carries a request/response register group in v0, so a bridge feeding a module `on sys` is itself instantiated `on sys`, with the UART line synchronized inside `std.uart`.
- A galena test stops at the `regs` port group: a test drives fields directly as port inputs (6.8, 6.9), and the bridge path is exercised through the firmware twin (quartzite s28), where firmware reaches the map through the attached form (6.8). A std bridge model and a register-transaction drive form for galena tests are v1.

### 6.11.1.9 `std.capture` (v0.5)

`std.capture#(res: d_fast, k: n)(pin: <signal>)`, with the output `edges: out ts_edge<step_dom>`, timestamps edges of `pin` in a fast domain `d_fast` and hands one record per step to the step domain through a `handshake` (6.7). It is a std module, not a seventh crossing primitive. Contract: at most `k` edges per step (`k` declared); overflow is a counted event, never silent, and an overflow output that the design leaves unconnected is `G60404 capture_overflow_unhandled`. The capture resolution enters the plant-solver term table (6.4) as a `delay` term bounded by one `d_fast` period.

### 6.11.1.10 `std.emul.*` (v1)

Synthesizable `bind` modules that emulate the sensors a controller reads, legal only under `profile test_rig` (6.9 build profiles): `ads_spi` (SPI ADC slave), `sigma_delta` (modulator), `quadrature` and `hall` (generators driven by a plant angle), each `side plant`. Each declares its part facet from cuprite and adds `unmodelled` terms for anything the facet has that the emulator omits (noise, INL, conversion jitter), default `retire: bench`.

### 6.11.1.11 `std.sincos`

```galena
inst trig = std.sincos#(addr_bits: 10)(theta: theta_e);
// trig.sin, trig.cos: out fixed<i16, frac: 14> at d, the values for the `theta` of the previous cycle; trig.err: fixed<i16, frac: 14> (compile-time constant)
```
- Parameter `addr_bits: pos where addr_bits in 4..=12`: the table holds one quarter wave of `2^addr_bits` words of `fixed<i16, frac: 14>`; the lookup uses the top `addr_bits + 2` bits of `theta` (two quadrant bits, `addr_bits` address bits) and ignores the rest. Port `theta: turn<n>` with `n >= addr_bits + 2` (a narrower angle is `G22105 width_for_param`).
- One block memory with two read ports where the kit has one (the ECP5 kit: one `bram` unit at `addr_bits: 10`), else two memories; `read_latency: 1cycles`, so `sin` and `cos` follow `theta` by exactly one cycle and are registered. The mapping is printed in the Derived sizes row.
- Published constant `trig.err`: the bound on `|sin - sin(theta)|` and `|cos - cos(theta)|`, equal to the angle truncation `2 * pi / 2^(addr_bits + 2)` plus half an LSB of `fixed<i16, frac: 14>`, rounded up to an LSB (`addr_bits: 10`: 0.00159, 26 LSB). The model invariant is that bound; it is checked by enumeration of all `2^(addr_bits + 2)` addresses when the std package is built, a total check rather than a depth-bounded one.
- A consumer that needs both values for one instant latches them in the same cycle (6.11.2 latches them with the ADC sample). Tier: v0. A CORDIC impl of the same model (no memory, `n` cycles) is v0.5.

## 6.11.2 The program: BLDC current loop in fabric

Board: the variant `esc_f` of cuprite 7.19: the three bridge legs' gates and the brake chopper's gates on FPGA pins, the off-chip SPI ADC `adc0` (two channels) on FPGA pins, the MCU as bus master of `regs` through the SPI register link (nets `bus_sck`, `bus_cs_n`, `bus_mosi`, `bus_miso`), the heartbeat net `hb` (pull-down) from an MCU pin to an FPGA pin, the interrupt line `irq` from an FPGA pin to an MCU pin, and the motor encoder lines `enc_a`, `enc_b` on FPGA pins. The `require` rows in which it differs from `esc_a` are listed in cuprite 7.19, Variant `esc_f` (galena proves the two `duty_max` rows, `hard_fault` and the derived `dead_time` rows; `phase_limit` has no v0 prover, cuprite 7.21). Target: the v0 ECP5 kit `galena:kit.lattice.ecp5@0` on the first-party open flow (6.9). Controller: d/q PI current loop at 20 kHz in fabric. Plant on the rig: a PMSM with its 2-level inverter and brake chopper at `ts = 500ns` on the same FPGA under `profile test_rig`.

Tiers: the release design (`foc_current` and its file-level top) is v0. `profile test_rig` with `rig(<name>)` and a hand-authored rig plant is v0.5 (CANON K26); the generated plant solver (`lower plant`) and the emulators `std.emul.*` used in `rig_top` below are v1. Board numbers (`t_hb_max`, `t_bridge_off_max`, the ADC timing) are cuprite 7.19's; the MAC count of the plant schedule is an estimate. Design manifest: `[galena] design = "foc_current"`, so the design subject is `galena:foc_current` (6.3).

```galena
use cuprite:esc_f@r1.board_netlist as board;     // a board subject always carries its revision (lithos 2.4)
use cuprite:esc_f@r1.pin_map as pins;            // read by the generated constraints (6.10); the program names no pin
use cuprite:esc_f@r1.power_modes as modes;       // drive(f_pwm 20kHz, align .center) (CANON K2, K14)
use esc_f_bus.{Axil, link};                      // workspace package: proto Axil (with its model, 6.5) and the register-link slave
use esc_f_math.{clarke, park, ipark, svm};       // workspace package: four combinational `fn`s, signatures below the program
use std.Enable;

const io  = { io_standard: .lvcmos33 };          // field attributes are records, so a shared demand is one spread (6.10)
const io8 = { ..io, drive: 8mA };
carry interface: Interface role value {          // an authored literal: computed_from [] (CANON K8, K36)
    osc:     in bool { ..io, role: .clock }     source "100MHz oscillator, 50ppm",
    btn_rst: in bool { ..io, role: .reset }     source "reset supervisor output",
    hb:      in bool { ..io, role: .heartbeat } source "MCU heartbeat, CANON K37",
    bus_sck: in bool { ..io }, bus_cs_n: in bool { ..io }, bus_mosi: in bool { ..io },
    bus_miso: out bool { ..io8 },
    adc_sck: out bool { ..io8 }, adc_cs_n: out bool { ..io }, adc_mosi: out bool { ..io },
    adc_miso: in bool { ..io },
    enc_a: in bool { ..io }, enc_b: in bool { ..io },
    gates: out bits<6> { ..io8 } source "bit 2k = leg k high, bit 2k+1 = leg k low",
    brake: out bits<2> { ..io8 } source "bit 0 = chopper high, bit 1 = chopper low",
    irq: out bool { ..io },
} source "esc_f ICD r1";                         // covers every field without its own source (6.10)

fabric {
    clocks: { sys: { from: board.osc, pll: 100MHz, buffer: .global },
              cap: { from: board.osc, pll: 200MHz, buffer: .global } },   // one PLL: related (recorded), still crossed (6.7)
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles },
             cap_rst: { from: board.btn_rst, sync: cap, stretch: 16cycles } },
    target: lattice.ecp5@0,
}
reset_group all_rst { sys_rst, cap_rst }
policy { ..std.policy, transfer.on_full: explicit, waivers: 0, dep_waivers: 0 }
budget { lut: 12_000, ff: 9000, bram: 8, dsp: 16, fmax: 100MHz }

enum Step { .idle, .clarke, .park, .err, .prod, .acc, .out, .ipark, .svm, .clamp }

module foc_current(bus: Axil, enc_a: bool at async(enc_a), enc_b: bool at async(enc_b),
                   hb: bool at async(hb) { role: .heartbeat },
                   adc_sck: out bool, adc_cs_n: out bool, adc_mosi: out bool, adc_miso: bool at async(adc_miso),
                   gates: out bits<6>, brake: out bits<2>,
                   irq: out bool { irq: .level, clear: regs.flags }) on sys side controller {
    regmap regs on bus {
        id_ref, iq_ref: fixed<i15, frac: 12> rw commit at loop.sample group refs reset_on wd.trip;
        kp, ki:         fixed<i16, frac: 12> rw commit at loop.sample group gains reset_on wd.trip;
        theta_off:      dturn<16> rw commit at loop.sample reset_on wd.trip;                      // electrical zero, written by firmware after alignment
        duty_lim:       fixed<u16, frac: 16> rw = 0.88 in 0.0..=0.88 commit at pwm.valley reset_on wd.trip;   // authored range: the K2 clamp (6.11.3 step 4)
        brake_duty:     fixed<u16, frac: 16> rw = 0.0 commit at pwm.valley reset_on wd.trip;
        enable:         Enable rw = .disabled commit at pwm.valley reset_on wd.trip;              // CANON K37: reset .disabled, returned there by the trip
        flags:          Flags rw;                                                                // w1c: tripped, enc_skip, overrun
    }
    model {                                                                      // the algorithm as two atomic actions; no sequencing
        state meas: [2]fixed<i15, frac: 12> = [0.0, 0.0] reset_on [wd.trip];                  // i_a, i_b of the last conversion
        state sn, cs: fixed<i16, frac: 14> = 0.0 reset_on [wd.trip];                          // sine and cosine latched with it
        state integ_d, integ_q: fixed<i32, frac: 24> = 0.0 reset_on [wd.trip] sat(-4.0, 4.0); // init 0 at domain reset; the trip is the loop's mode entry (6.4 state lifecycle)
        action hold when wd.trip or regs.enable != .enabled { meas = [0.0, 0.0]; sn = 0.0; cs = 0.0; integ_d = 0.0; integ_q = 0.0; }   // bridge off: G70303 state_runs_while_off
        action step when adc.sample.valid and regs.enable == .enabled and not wd.trip {                                        // a written PI law per axis (its integrator narrows with `.trunc`; exact here: the product carries 24 fraction bits, so `.trunc` drops nothing), anti-windup clamp by the saturation `sat(-4.0, 4.0)` of its state
            let m = adc.sample orelse meas; meas = m; sn = trig.sin; cs = trig.cos; let i_dq = park(clarke(m), trig.sin, trig.cos);
            integ_d = (integ_d + regs.ki * (regs.id_ref - i_dq[0])).to(fixed<i32, frac: 24>, .sat, .trunc);
            integ_q = (integ_q + regs.ki * (regs.iq_ref - i_dq[1])).to(fixed<i32, frac: 24>, .sat, .trunc);
        }
        invariant integ_bounded: integ_d.abs() <= 4.0 and integ_q.abs() <= 4.0;   // restates sat(-4.0, 4.0); it exercises invariant and cannot fail
    }
    impl refines model map { meas = i_ab, sn = sin_h, cs = cos_h, integ_d = acc_d, integ_q = acc_q } at loop.step_done {
        inst pwm  = std.carrier#(mode: modes.drive)();                           // events pwm.valley, pwm.peak
        inst wd   = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
        inst adc  = std.spi_adc#(facet: board.adc0, f_sck: 20MHz)(sck: adc_sck, cs_n: adc_cs_n, mosi: adc_mosi, miso: adc_miso, start: loop.sample);   // the part facet through the board_netlist alias
        inst loop = std.sampler#(carrier: pwm, lead: 0s)(done: st == .clamp);   // loop.sample, loop.step_done
        inst enc  = std.quadrature#(shift: 2)(a: enc_a, b: enc_b);               // 4096-line encoder; enc.theta: turn<16> mechanical
        let theta_e = enc.theta * 7 + regs.theta_off;                            // electrical angle: 7 pole pairs, wraps; turn<16> + dturn<16>
        inst trig = std.sincos#(addr_bits: 10)(theta: theta_e);                       // trig.sin, trig.cos: fixed<i16, frac: 14>, one cycle behind theta_e

        state st: Step = .idle;                                                  // the step sequencer: at most one multiplier layer or one add-and-saturate per state
        state i_ab, i_albe, i_dq: [2]fixed<i15, frac: 12> = [0.0, 0.0];
        state sin_h, cos_h: fixed<i16, frac: 14> = 0.0;
        state acc_d, acc_q: fixed<i32, frac: 24> = 0.0;
        state e_dq: [2]fixed<i16, frac: 12> = [0.0, 0.0]; state prod_i, prod_p: [2]fixed<i32, frac: 24> = [0.0, 0.0];
        state v_dq, v_albe: [2]fixed<i16, frac: 14> = [0.0, 0.0];
        state duty_raw, duty: [3]fixed<u16, frac: 16> = [0.0, 0.0, 0.0];
        state irq_q: bool = false;

        match st {
            .idle   => { if adc.sample.valid { i_ab = adc.sample orelse i_ab; sin_h = trig.sin; cos_h = trig.cos; st = .clarke; } },
            .clarke => { i_albe = clarke(i_ab); st = .park; },
            .park   => { i_dq = park(i_albe, sin_h, cos_h); st = .err; },
            .err    => { e_dq = [regs.id_ref - i_dq[0], regs.iq_ref - i_dq[1]]; st = .prod; },   // fixed<i15, frac: 12> - fixed<i15, frac: 12> is fixed<i16, frac: 12>
            .prod   => { prod_i = [regs.ki * e_dq[0], regs.ki * e_dq[1]]; prod_p = [regs.kp * e_dq[0], regs.kp * e_dq[1]]; st = .acc; },   // fixed<i16, frac: 12> * fixed<i16, frac: 12> is fixed<i32, frac: 24>
            .acc    => { acc_d = (acc_d + prod_i[0]).to(fixed<i32, frac: 24>, .sat, .trunc).max(-4.0).min(4.0);   // fixed<i32, frac: 24> + fixed<i32, frac: 24> is fixed<i33, frac: 24>; narrowed, then the anti-windup clamp
                         acc_q = (acc_q + prod_i[1]).to(fixed<i32, frac: 24>, .sat, .trunc).max(-4.0).min(4.0); st = .out; },
            .out    => { v_dq = [(prod_p[0] + acc_d).to(fixed<i16, frac: 14>, .sat, .round_half_even), (prod_p[1] + acc_q).to(fixed<i16, frac: 14>, .sat, .round_half_even)]; st = .ipark; },
            .ipark  => { v_albe = ipark(v_dq, sin_h, cos_h); st = .svm; },
            .svm    => { duty_raw = svm(v_albe); st = .clamp; },
            .clamp  => { for k in 0..3 { duty[k] = duty_raw[k].min(regs.duty_lim); } st = .idle; },   // the clamp the K2 proof reads; `done` is true in this cycle
        }
        if wd.trip or regs.enable != .enabled { st = .idle; i_ab = [0.0, 0.0]; i_albe = [0.0, 0.0]; i_dq = [0.0, 0.0]; sin_h = 0.0; cos_h = 0.0; e_dq = [0.0, 0.0]; prod_i = [0.0, 0.0]; prod_p = [0.0, 0.0];
            acc_d = 0.0; acc_q = 0.0; v_dq = [0.0, 0.0]; v_albe = [0.0, 0.0]; duty_raw = [0.0, 0.0, 0.0]; duty = [0.0, 0.0, 0.0]; }   // bridge off: the duty cone holds its reset values (G70303 state_runs_while_off); last assignment wins

        inst ph_a = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: duty[0], kill: wd.trip, enable: regs.enable == .enabled);
        inst ph_b = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: duty[1], kill: wd.trip, enable: regs.enable == .enabled);
        inst ph_c = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: duty[2], kill: wd.trip, enable: regs.enable == .enabled);
        inst br_b = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.brake_duty, kill: wd.trip, enable: regs.enable == .enabled);
        gates = ph_c.lo.as_bits() ++ ph_c.hi.as_bits() ++ ph_b.lo.as_bits() ++ ph_b.hi.as_bits() ++ ph_a.lo.as_bits() ++ ph_a.hi.as_bits();   // bit 0 = ph_a.hi (6.2 `++`, MSB first); wiring, so the outputs stay registered (6.10)
        brake = br_b.hi.as_bits() ++ br_b.lo.as_bits();   // bit 1 (chopper low, the sinking switch) = br_b.hi, the duty output; bit 0 (chopper high) = its complement (cuprite 7.3, net role brake_sink)
        regs.flags.tripped.hw_set(wd.trip);
        regs.flags.enc_skip.hw_set(enc.skips);
        regs.flags.overrun.hw_set(loop.overrun and regs.enable == .enabled and not wd.trip);   // no step runs while off (6.11.1.5): not an overrun
        irq_q = regs.flags.tripped.value or regs.flags.enc_skip.value or regs.flags.overrun.value;
        irq = irq_q;                                                             // a pin-bound output is driven by a register (6.10)
    }
}
layout Flags: u32 { tripped: bool w1c, enc_skip: bool w1c, overrun: bool w1c, _: u29 }

inst bus_link = link#(f_sck_max: 10MHz)(sck: board.bus_sck, cs_n: board.bus_cs_n, mosi: board.bus_mosi, miso: board.bus_miso) on sys;   // oversampled in sys, every input through ff_sync (6.7, 6.10)
inst ctl = foc_current(bus: bus_link.bus, enc_a: board.enc_a, enc_b: board.enc_b, hb: board.hb,
                       adc_sck: board.adc_sck, adc_cs_n: board.adc_cs_n, adc_mosi: board.adc_mosi, adc_miso: board.adc_miso,
                       gates: board.gates, brake: board.brake, irq: board.irq) on sys;
carry regmap = ctl.regs.schema();           // galena:foc_current.regmap (quartzite: `use galena:foc_current.regmap as regs;`)

require fmax_met: timing.slack(sys) >= 0.5ns evidence derived vendor.pnr(foc_current);   // the kit's timing_margin, 5 percent of 10 ns (6.9); hold is a derived report-level claim on this kit

test loop_steps for ctl runs [sim] {
    drive regs.enable: step(.disabled -> .enabled, at: 1us); expect stepped: count(loop.step_done) in 1..=2 within (6000cycles at sys);   // enable commits at the first valley after 1us (at most 4998 cycles); the step ends adc.t_frame plus 10 cycles later
}

test pi_step for ctl runs [twin(model), sim] {        // covers action `step`: an expectation on the state it writes (6.4)
    drive regs.id_ref: seq(1.0);
    drive regs.ki: seq(0.5);
    drive regs.enable: step(.disabled -> .enabled, at: 1us);   // the .wr pulse of the change clears wd (6.8; a `for ctl` run is out of reset from edge 0, 6.9); a disabled loop holds
    expect integ_two_steps: model.integ_d == 1.0 within (11000cycles at sys);         // undriven adc_miso reads 0 A, so each step adds ki * (1.0 - 0) = 0.5
}

test integ_held_while_disabled for ctl runs [twin(model), sim] {   // covers action `hold`: enable never written; on sim the refinement monitor at loop.step_done refutes a sequencer that runs while off; the reset after an enabled period is the one-step check of G70303 state_runs_while_off (6.11.1.5)
    drive regs.id_ref: seq(1.0);
    drive regs.ki: seq(0.5);
    expect held: count((model.integ_d != 0.0).rose()) in 0..=0 within (11000cycles at sys);
}

test reset_skew_safe runs [sim] {                     // closes the reset_skew entry of reset_group all_rst (chapter 11, 11.4)
    fault all_rst: reset_skew(3cycles at sys) at (50cycles at sys);
    expect gates_stay_off: count((ctl.gates != 0b000000).rose()) in 0..=0 within (400cycles at sys);
}

test loop_inputs_survive_faults for ctl runs [sim] {   // closes glitch and metastable of the synchronizers in wd, enc and adc (N14-L56: each fault changes a first-stage sample)
    drive hb: step(false -> true, at: 0.4us);                 // a beat at edge 40: wd's counter restarts
    drive regs.enable: step(.disabled -> .enabled, at: 0.5us);  // edge 50: the .wr pulse clears the trip (6.11.1.4); commit waits for the first valley, after the run
    drive enc_a: step(false -> true, at: 0.6us);              // edge 60: one count up (a leads b, 6.11.1.7)
    drive enc_b: step(false -> true, at: 0.8us);              // edge 80: a second count up, so the unfaulted theta is 2 x 2^2 = 8 LSB
    drive adc_miso: step(false -> true, at: 1us);             // edge 100: the latest drive edge, the anchor of every within bound
    fault hb: metastable(settle: 1cycles at sys) at (40cycles at sys);
    fault enc_a: metastable(settle: 1cycles at sys) at (60cycles at sys);
    fault enc_b: metastable(settle: 1cycles at sys) at (80cycles at sys);
    fault adc_miso: metastable(settle: 1cycles at sys) at (100cycles at sys);
    fault hb: glitch(width: 1.5cycles at sys) at (120cycles at sys);        // 1.5 cycles: present at one or two edges whatever the seed
    fault enc_a: glitch(width: 1.5cycles at sys) at (140cycles at sys);     // a low pulse on a high pin (6.9): one count and the opposite count
    fault enc_b: glitch(width: 1.5cycles at sys) at (160cycles at sys);
    fault adc_miso: glitch(width: 1.5cycles at sys) at (180cycles at sys);
    expect theta_kept: enc.theta.as_bits() == 0x0008 after 3us;            // the unfaulted angle, from edge 300 to the end
    expect trip_low: not wd.trip after 1us;                                 // the unfaulted trip: low from the enable write on
    expect gates_off: count((gates != 0b000000).rose()) in 0..=0 within (400cycles at sys);   // the unfaulted gates: enable has not committed (adc_miso reaches them through the duty cone)
}

test trip_holds_through_bus_and_reset_faults runs [sim] {   // whole design: closes glitch and metastable of the bus_link synchronizers and the sys reset synchronizer on btn_rst (the cap one has no reader and no entry, 6.9)
    drive board.btn_rst: step(true -> false, at: 0.3us);      // reset released at edge 30
    drive board.bus_sck: step(false -> true, at: 0.5us);
    drive board.bus_mosi: step(false -> true, at: 0.6us);
    drive board.bus_cs_n: step(false -> true, at: 0.7us);     // edge 70: the anchor; no frame has the bits of a transfer
    fault board.btn_rst: metastable(settle: 1cycles at sys) at (30cycles at sys);
    fault board.bus_sck: metastable(settle: 1cycles at sys) at (50cycles at sys);
    fault board.bus_mosi: metastable(settle: 1cycles at sys) at (60cycles at sys);
    fault board.bus_cs_n: metastable(settle: 1cycles at sys) at (70cycles at sys);
    fault board.bus_sck: glitch(width: 1.5cycles at sys) at (120cycles at sys);
    fault board.bus_mosi: glitch(width: 1.5cycles at sys) at (140cycles at sys);
    fault board.bus_cs_n: glitch(width: 1.5cycles at sys) at (160cycles at sys);
    fault board.btn_rst: glitch(width: 0.3cycles at sys) at (200cycles at sys);   // a reset-role glitch always asserts reset_sync for its stretch (6.9)
    expect no_write: count(ctl.regs.enable.wr.rose()) in 0..=0 within (400cycles at sys);   // the unfaulted bus: no register write
    expect stays_tripped: count(ctl.wd.trip.fell()) in 0..=0 within (400cycles at sys);    // the unfaulted trip: asserted from reset, no enable written
    expect gates_stay_off: count((ctl.gates != 0b000000).rose()) in 0..=0 within (400cycles at sys);
}

profile test_rig {
    module pmsm_plant(gates: bits<6>, brake: bits<2>, i_abc: out vec<fixed<i15, frac: 12>, 3>, theta: out turn<16>) on sys side plant
        lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(
            ts: 500ns,                       // ts.cycles_in(sys, .down) = 49 >= schedule latency
            num: fixed<i23, frac: 18>,
            schedule: serial(macs: 2),
            modes: table,                    // per-mode matrices in ROM; mode = (leg gate pairs, chopper gate pair, sign of phase current)
        )
        encloses within(derived);           // eps derived from the lowering's terms (6.4), never typed by hand; a lowered module has no body

    module rig_top(bus: Axil, hb: bool at async(hb) { role: .heartbeat }) on sys {   // the rig's bus master and beat: the esc_f MCU running quartzite esc_f, wired to the rig FPGA
        inst ctl     = foc_current(bus: bus, hb: hb, enc_a: enc_emu.a, enc_b: enc_emu.b, adc_miso: adc_emu.miso);   // outputs are left out and read as ctl.<port> (6.3)
        inst plant   = pmsm_plant(gates: ctl.gates, brake: ctl.brake);                                             // same domain: no crossing
        inst adc_emu = std.emul.ads_spi#(facet: board.adc0)(sck: ctl.adc_sck, cs_n: ctl.adc_cs_n, mosi: ctl.adc_mosi, value: plant.i_abc);
        inst enc_emu = std.emul.quadrature#(shift: 2)(theta: plant.theta);
    }
}
```

The listing is the design file; the workspace packages are not listed: the four `fn` bodies of `esc_f_math` are given below, the header of `esc_f_bus.link` after them, and the galena conformance suite carries `link` and `Axil` in full as the bus fixture `esc_f_bus` and the four `fn`s as the math fixture `esc_f_math` (galena cards, Shared fixtures; sources under `conformance/galena/_fixtures/esc_f_bus/` and `conformance/galena/_fixtures/esc_f_math/`). The four transforms are combinational `fn`s of the workspace package `esc_f_math`, ordinary fixed-point arithmetic of 6.2 with every narrowing written as `.to(<type>, overflow, round)`; the model and the impl call the same `fn`s, which is why the refinement is exact:

| `fn` | Signature | Body |
|---|---|---|
| `clarke` | `fn clarke(i: [2]fixed<i15, frac: 12>) -> [2]fixed<i15, frac: 12>` | `alpha = i_a`, `beta = (i_a + 2 * i_b) / sqrt(3)` (one constant multiply) |
| `park` | `fn park(ab: [2]fixed<i15, frac: 12>, sin: fixed<i16, frac: 14>, cos: fixed<i16, frac: 14>) -> [2]fixed<i15, frac: 12>` | `d = alpha * cos + beta * sin`, `q = beta * cos - alpha * sin` |
| `ipark` | `fn ipark(dq: [2]fixed<i16, frac: 14>, sin: fixed<i16, frac: 14>, cos: fixed<i16, frac: 14>) -> [2]fixed<i16, frac: 14>` | `alpha = d * cos - q * sin`, `beta = d * sin + q * cos` |
| `svm` | `fn svm(ab: [2]fixed<i16, frac: 14>) -> [3]fixed<u16, frac: 16>` | the three phase commands with min-max zero-sequence injection, as duties in `0.0..=1.0 - 2^-16` (saturated) |

The step is a sequencer because the chain Clarke, Park, PI, inverse Park, modulation is four multiplier layers deep and the `sys` period is 10 ns: at most one multiplier layer or one add-and-saturate per state (the PI law takes four states: error, products, accumulate with the clamp, output), ten cycles from the valid sample to `step_done`, against a carrier period of 4998 cycles. The timing of this listing is asserted by the conformance fixture's locked `impl_result`, not by this text. `esc_f_bus.link` has the header `module link#(f_sck_max: Hz)(sck: bool at async(sck), cs_n: bool at async(cs_n), mosi: bool at async(mosi), miso: out bool, bus: out Axil) on sys`.

## 6.11.3 What the compiler does

Wording in the steps below: "proved" is said of a `Proof@1` inequality the kernel re-derives. A row whose inputs include a std published constant (`t_dead_ctl`, `wd.t_trip`, `pwm.period`) lists that module's `Refines@2` invariant in `via`, so the row grades `estimated` in v0 (a bounded check at the printed depth and reduced parameter, 6.9), by the CANON K5 min-grade rule; no row of this design grades `exact` before the k-induction producer of v0.5.

Board rows on `esc_f`. The rows this design proves (`duty_max` per chain, `dead_time` per bridge, `hard_fault`) therefore grade `estimated` in v0, and cuprite 7.19 writes each of them `at estimated` or lower. The `phase_limit` export (cuprite 7.3, CU-B6) names galena as its prover on `esc_f`, because galena is the K6a commit owner. The claim that closes it, `require i_bound: <bound on the plant's phase current> evidence <rig test> proves cuprite:esc_f.bridge_a.phase_limit;`, needs a closed-loop run against the plant, and the plant is `profile test_rig` (v0.5, CANON K26; 6.15): a v0 `sim` run reads 0 A on the undriven `adc_miso` and would prove nothing. In v0 the row therefore reads `R26301 export_unproved` (`unproved: missing_evidence`, which galena returns for the export, 6.10: a report in plain `check`, an error under `--release`), and `esc_f` as a board is not a v0 release; the galena build, its own claims and the rows above are complete in v0 (decision GA-35).

1. Types. Fixed-point sums widen, every narrowing is written with both its overflow and its round argument (an omitted round argument is `G22301 fixed_point_rounding_missing`); `enc.theta * 7 + regs.theta_off` is the electrical angle, a `turn<16>` that wraps by definition (`turn * int` and `turn + dturn` are defined; `turn` plus an integer is `G22302 turn_mixed_with_int`).
2. Coherence. `refs`, `gains`, `theta_off`, `duty_lim`, `brake_duty` and `enable` commit at their events (holding registers derived, CANON K25; same domain, so no crossing is generated). Removing `commit at` from `duty_lim` raises `T20202 commit_point_missing` with the fix-it `commit at pwm.valley`. The commit owner is galena (PWM in fabric, CANON K6a); the exported `regmap` records it in field `commit_owner` (`CommitOwner { event, block }`, CANON K8). Every committed field and the integrator state in the cone of a `duty:` input name `wd.trip` in `reset_on`; removing it from any of them raises `G70302 trip_reset_missing` (`theta_off` reaches `duty:` only through `trig`, so neither code checks it, 6.11.1.5). Every `state` of that cone is held at its reset value while `wd.trip` is high or `enable` is not `.enabled` (the impl's hold branch and the model's `hold` action); leaving a state out of either raises `G70303 state_runs_while_off`. After a trip the firmware (`quartzite:esc_f.bus`) rewrites `refs`, `gains` and `theta_off` (after re-alignment, since the trip returned it to 0) and then writes `enable := .enabled`, which also pulses `wd.clear`; `duty_lim` returns to its 0.88 reset value and `brake_duty` to 0, which `quartzite:esc_f.regen` writes (quartzite appendix G, G.1b).
3. Dead time. `100ns.cycles_in(sys, .up)` at `sys` = 100 MHz +/- 50 ppm (period band 9.99950 ns ..= 10.00050 ns) is 11 cycles (10 cycles give 99.995 ns at the fastest clock), so the flop-to-flop gap is 11 cycles = 109.9945 ns ..= 110.0055 ns; the exported `t_dead_ctl` is that band widened at both ends by the kit constant `t_co_skew_max.hi` = 3 ns (6.7, 6.11.1.3), 106.9945 ns ..= 113.0055 ns with `computed_from: [cuprite:esc_f@r1.board_netlist]`, and the K6b margin cuprite 7.19 prints is re-derived from it; the kit packs each gate pair into IO cells, where its routed share reads 0 on every build (6.9, row 6), so the 2 ns routed allowance inside the 3 ns is margin on this kit. galena writes `board.bridge_a.t_dead_ctl` and `board.brake_a.t_dead_ctl` (one carrier, one `dead_time` parameter) and proves the K6b `dead_time` rows (CANON K6b): `t_dead_ctl.lo + t_dead_drv.lo >= t_d_off_max + t_f_max - t_d_on_min + pd_skew_hi + margin`, the right-hand numbers read from each row's `bounds` and `t_dead_drv` from the carry each row's `named_carries` lists (`board.drv.driver_config` for `bridge_a`, `board.drv_b.driver_config` for the chopper `brake_a`, whose two gate nets are on FPGA pins and driven by `br_b`; CANON K8), one proof per row (`galena:foc_current.proof.dead_time.bridge_a.dead_time`, `galena:foc_current.proof.dead_time.brake_a.dead_time`, CANON K1). Refuted is `C53703 dead_time_short`; no `proved` or `refuted(..)` proof is `C53722 dead_time_unproved`.
4. ADC window (CANON K2, center-aligned, `k_align` 2). With `duty_lim` allowed up to 0.95 the low-side on time per half period is `0.05 x pwm.period.lo / 2 - t_dead_ctl.hi` = 0.05 x 24.98875 us - 0.113 us = 1.136 us (`pwm.period.lo / 2` = 2499 x 9.99950 ns; the hold instant `board.t_after_valley`, which is the sampler trigger, 6.11.1.2, is `0s`, `lead: 0s`) < `t_valid.hi + t_sample.hi` = 2.26 us + 0.5 us = 2.76 us (`board.i_a.t_sample` is the export of `ctl.adc`, the ADC owner of `i_a` and `i_b`; `i_b` has the same window), so `C53701 current_sampled_early` is refuted. The program therefore authors the range of `duty_lim` as `0.0..=0.88` (a literal, `computed_from: []`; writes above it saturate to it, 6.8; the proof, not the regmap, relates it to `duty_max_allowed`, CANON K2), and every phase-leg `duty:` input is clamped to `duty_lim` in the impl: window `0.12 x 24.98875 us - 0.113 us` = 2.886 us >= 2.76 us, proved (the stored clamp is 0.88 rounded toward zero to the `fixed<u16, frac: 16>` LSB, 0.879990, which only lengthens the window, 6.2). The returned proofs are `galena:foc_current.proof.settle_window.duty_max.i_a` and `..duty_max.i_b`. cuprite's pre-identify `.wc` `duty_max_allowed` for `esc_f` with this `t_dead_ctl` is `1 - (2.76 us + 0.113 us) x 40 kHz` = 0.885, so the clamp 0.88 sits below it.
5. SPI ADC. `k = ceil(100.005 MHz / (2 x 20 MHz))` = 3, so SCK is `100 MHz / 6` = 16.67 MHz at nominal and at most 16.668 MHz at the fastest clock; `k = 3 > s_sync = 2`; the capture half period is `3 x 9.99950 ns` = 29.9985 ns, which must cover `board.fpga.io.t_co.hi` plus the `adc0` facet's `t_co.hi` plus the board round trip `t_rt.hi` (cuprite 7.19) plus the input path `t_in.hi` (6.11.1.6; both `pre_layout` until layout and place and route); with that and the facet's `f_sck_max.lo >= 20 MHz` no `G22303 spi_rate_exceeds_facet`. The register link `bus_link` is a slave: its return path needs `4 x 10.0005 ns + t_in.hi + board.fpga.io.t_co.hi + t_rt.hi + board.mcu.spi.t_su.hi <= T_sck.lo / 2` (6.7; `esc_f_bus.link` states it as a `require`; `t_in` and `t_rt` `pre_layout`), which is why its `f_sck_max` is 10 MHz and not `f_sys / 4`: at 10 MHz about 10 ns remain for the four delays. galena writes `board.i_a.t_sample` and `board.i_b.t_sample` = the facet's `t_acq` (CANON K2).
6. Panic path (CANON K37, CU-B2 row 1). Beats on `hb` reset `wd`'s counter; `wd.t_trip` = `399_999 x 9.99950 ns ..= 400_003 x 10.00050 ns` = 3.99979 ms ..= 4.00023 ms (`t_wd` 400_000, `s_sync` 2). With `esc_f`'s row 2 bounds `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms and row 1 `t_bridge_off_max` 8 ms (cuprite 7.19): `2.1 + 4.00023 + 0.05 = 6.15023 <= 8`, `3.99979 > 2.1`, `4.00023 < 20`. `enable` resets to `.disabled` and is `reset_on wd.trip`, and every leg and `br_b` take `kill: wd.trip`: the three `panic_path` inequalities are proved (`galena:foc_current.proof.panic_path.hard_fault`), with the premise `clock_present(board.osc)` listed in the proof's `premises` (6.3, Reset style) and discharged by the clock-loss supervisor `sup` of `esc_f` (cuprite 7.19), and `wd.t_trip` resting on the watchdog's std invariant in `via`. Row 2 is `heartbeat_ceases` from `quartzite:esc_f.watchdog` (`2 x 1 ms + hb_jitter <= 2.1 ms`, `1.5 s >= 20 ms` under `iwdg.start: software`; cuprite 7.19, quartzite s21.4).
7. Safe off. The off-proof `outputs == off_level while (kill or not enable or in reset)` is checked for all four legs as the `std.half_bridge` invariant (grade `estimated`, depth printed; refuted, or unproved for any reason, is `G70301 safe_off_unproved`); the `in reset` part holds with no clock through the asynchronous clear, the rest under the premise `clock_present(board.osc)`. The module has exactly one `role: .heartbeat` port and its watchdog beats on it. Every pin-bound output is a register or a std cell output with a glitch-free model, reached through wiring only: `gates` and `brake` are concatenations of `std.half_bridge` outputs, `irq` is `irq_q` (`G50401 output_unregistered` otherwise).
8. Ladder (the `target(..)` backend of the `twin` level is v0.5, 6.9). `twin/host` checks logic on the model and `sim/galena` at 2 `x_initial` seeds checks `num` on the mapped state through the refinement monitor (6.4; 6.9 `LoweringManifest@1`), evidence that closes no `retire:` term (CANON K12); BMC (v0) bounds the half-bridge invariants and commit coherence as `Refines@2` outcomes (`estimated` until k-induction, CANON K25); `twin/target(ecp5)` runs the release bitstream on the part; `bench/rig(ecp5_rig)` (v0.5) closes controller-side `bench` residuals; parasitics stay `retire: bench(<article>)` on the real drive and show in `hil_debt`.
9. Plant (v1). regolith discretises `drive_a#fit=2` at 500 ns; intervals prove the `fixed<i23, frac: 18>` ranges (`G60401 range_unprovable` otherwise); the `serial(macs: 2)` schedule of about 40 MACs is checked against `ts.cycles_in(sys, .down)` = 49 cycles (`G50301 solver_step_overrun` otherwise); the carrier-to-step ratio `50 us / 500 ns` = 100 is inside `10..=100`, so the lowering adds a `delay` term (`G60402 step_too_coarse` below 10); intra-step switching is a rig-only `closed(derived)` term; the relation is `encloses within(derived)`.
10. Tests and coverage. `pi_step` fires action `step` and `integ_held_while_disabled` fires action `hold`, each on the model and the impl, and each holds an expectation on the integrator the action writes, which is what covers them (`G70102 action_uncovered` without it; a firing nothing observes stays `open`, 6.4); `loop_steps` shows the loop runs once enabled. A crossing entry is covered only by a fault that changes a first-stage sample and an expectation in its fan-out (chapter 11, 11.4; decision N14-L56), so each faulted pin is driven with a transition at the `metastable` edge (the first eligible edge always resolves to the old value, 6.9, so the sample differs whatever the seed), each `glitch` is 1.5 cycles wide (present at one or two edges whatever the seed), and each expectation holds the value the unfaulted run has. `loop_inputs_survive_faults` runs `ctl` (`for ctl`, because it writes `enable`, 6.8): it beats `hb` and writes `enable`, so the trip is low before the faults, and expects `enc.theta` at the unfaulted 8 LSB, the trip low and the gates off, closing the entries of the synchronizers inside `wd`, `adc` and `enc`; `trip_holds_through_bus_and_reset_faults` runs the whole design (no `for`) and closes those of `bus_link` and of the `sys` reset synchronizer on `btn_rst` (the `cap` one has no reader, is listed `unloaded` and has no entry, chapter 11, 11.4; no register write, the trip held, the gates off); `reset_skew_safe` closes the `reset_skew` entry of `all_rst` (chapter 11, 11.4, Coverage as obligations). The `match st` arms of the sequencer are each taken by `pi_step`. With `waivers: 0` a release with any of those entries unclosed is refused at the coverage gate.
11. Release. `gln build` emits SystemVerilog, runs the first-party flow (Yosys, nextpnr, `ecppack`) and writes the `impl_result` carry, which names the bitstream as a store blob; `lithos check --release` reads `fmax_met` and the derived timing claims against it through the Path check (6.9; the first stage of each synchronizer is excluded and listed, one stage-to-stage route of each synchronizer is held to half a period, each gate pair's routed skew to `t_co_skew_max.hi - t_pad_skew`, and hold is a report-level row on this kit, with any hold violation the router logs or the kit's minimum-corner read finds refused by row 7; an engine of the flow that exits nonzero is `G80103 impl_flow_failed` and leaves no `impl_result`), and the release record carries the bitstream's sha256 as `H_bit`. Building `foc_current` in `profile release` is clean (the sequencer's timing is asserted by the conformance fixture's locked `impl_result`); building `rig_top` as a release image raises `G70201 rig_logic_in_release`.

## 6.11.4 What each line buys

- `interface` is authored before the board exists; cuprite reads it to place the FPGA and bind nets. `osc` and `btn_rst` are the `clock` and `reset` roles, so `fabric` may source `sys`, `cap` and their resets from them and neither is an async data input. `hb` is the `heartbeat` role: cuprite finds the beat net through it (CANON K37). A `bits<w>` field (`gates`, `brake`) is bound bit by bit; the bit-to-net order is cuprite's binding (`esc_f`: `drive_a` reads `from galena:foc_current.gates` and `.brake`), and the field's `source` states the order galena assumes. Pins, banks and polarity come back through `board_netlist` and `pin_map`; the ECP5 kit emits one LPF `LOCATE COMP` line per bound pin and one `IOBUF PORT` line per `io_standard` and `drive` demand, and checks that every emitted line names a port of the netlist (6.15).
- `fabric` builds `sys` and `cap` from one PLL; the two domains are recorded `related(sys, cap, ratio: 2)` and still need a crossing primitive in v0, which this design never needs: the release design and the rig both run in `sys` and use `cap` for nothing. `cap` is declared for the v0.5 `std.capture` gate timestamping and keeps the conformance fixture (two domains, one `reset_group`) stable; the kit keeps a declared domain's clock buffer and reset synchronizer even when nothing loads them, and the Timing claims section prints `no_paths` for `cap`.
- `use cuprite:esc_f@r1.power_modes` lets `std.carrier` read `f_pwm` and `align` instead of restating them; the K2 and K37 proofs read the same numbers.
- `esc_f_bus.link` is a workspace-package module (not std): an SPI register-link slave that oversamples the MCU's bus pins in `sys` (`f_sys >= 4 * f_sck` for sampling and the return-path bound for `miso`, 6.7: 10 MHz here) and presents the on-chip `Axil` proto. It runs `on sys`, so `bus_link.bus` meets `ctl` in `sys` with no crossing. Firmware reaches `regs` through the attached form over that link (6.8).
- The `regmap` is the single source of the registers firmware writes. Each committed field has a holding register and an active register (derived), and a write lands only at its event; `group refs` and `group gains` commit as units, so the PI loop never runs with a new `kp` and an old `ki`. `duty_lim`'s range is the clamp the window proof reads. `enable` is the one off switch: reset `.disabled`, returned there by the trip, re-armed only by a committed write.
- `std.heartbeat_watchdog` is the fabric half of the K37 panic path: if the MCU stops beating, the outputs go off within `wd.t_trip.hi` of the last beat and stay off until firmware re-arms them.
- The `model` is what software and the ladder rely on: the last sample, the latched sine and cosine, two integrator states with their reset events and saturation, two actions (`hold` while the bridge is off, `step` on each valid sample) and one invariant. It is the algorithm in one atomic step; the impl spends ten cycles on it, and `map { .. } at loop.step_done` compares the two only when a step completes (6.4, Latency). Because `foc_current` exports a regmap, std policy requires the model (`G70103 model_required` without it). Model and impl call the same `fn`s on the same types, so the relation holds exactly on the mapped state; a design whose impl narrows where its model does not writes `refines model within(derived)` instead (6.4).
- The clamp loop in the impl is the structural fact the K2 proof needs: every phase-leg `duty:` input is at most `duty_lim`, and `duty_lim` is at most 0.88.
- `std.half_bridge` carries dead time, kill and enable as proved invariants; the program writes no dead-time counter and no shoot-through guard. The chopper `br_b` is a half-bridge instance like the legs, so it takes the same kill, enable and dead-time proof.
- `carry regmap = ctl.regs.schema();` publishes `galena:foc_current.regmap`: a file-level carry belongs to the design, so its subject is `galena:<design>.<name>` (6.8).
- The six tests are the minimum the release gate needs: `pi_step` covers the model action `step` and the sequencer arms, `integ_held_while_disabled` covers `hold`, `loop_steps` shows the loop runs, `loop_inputs_survive_faults` and `trip_holds_through_bus_and_reset_faults` close the input and reset synchronizers' coverage entries, `reset_skew_safe` closes the reset group's. Only `pi_step`, `integ_held_while_disabled`, `loop_steps` and `loop_inputs_survive_faults` write registers, and they drive the fields directly (6.8); none drives the bus.
- `profile test_rig` keeps every rig-only construct (the plant and the emulators) out of the release image; the rig plant reads `drive_a#fit=2` pinned literally (an unpinned read is `R26332 fit_unpinned`).
