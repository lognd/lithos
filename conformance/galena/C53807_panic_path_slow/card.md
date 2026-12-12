# A17. `C53807 panic_path_slow`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A17. `C53807 panic_path_slow``.

- Bug class: A heartbeat watchdog too slow to switch the bridge off within the board's bound.
- Evidence: (no mined commit; rule from 6.11.1.2, 6.11.1.4 and CANON K37).
- Naive galena (`refuse/src/main.gln`): the release half of the [6.11.2](../../../docs/spec/galena/6_11_complete_program.md#6112-the-program-bldc-current-loop-in-fabric) listing (its line 1, `use cuprite:esc_f@r1.board_netlist as board;`, through the closing `}` of test `trip_holds_through_bus_and_reset_faults`, line 176), with line 64 replaced by:
```galena
        inst wd   = std.heartbeat_watchdog#(t_wd: 900_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);   // 9 ms at 100 MHz
```
- Fixtures: cuprite `esc_f` CU-B2 rows: `t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms; both `carries.toml` hold the row-2 `proofs` record of A12.
- Expected: `C53807 panic_path_slow`, layer galena stage 7, prover of CU-B2 row 1 (CANON K37, RTL PWM), emitter `galena`, at `src/main.gln:64:45`.
- Correct galena (`accept/src/main.gln`): the same release half as printed in 6.11.2, whose line 64 is:
```galena
        inst wd   = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
```
- Why better: The three K37 inequalities are checked against the published trip-latency band, synchronizer and sampling quantum included, not against a hand estimate of `t_wd * period`.
