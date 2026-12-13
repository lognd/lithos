# A16. `C53703 dead_time_short`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A16. `C53703 dead_time_short``.

- Bug class: Fabric dead time shorter than the gate driver and FET corners require (brake chopper included).
- Evidence: [A] odriverobotics/ODrive@1734f86 and @f3a484d (brake-resistor dead-time violation check and a polarity bug on the chopper leg).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../../../docs/spec/galena/6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 177), with line 100 replaced by:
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
