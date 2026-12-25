Status: current

Rule: ENABLE goes high only after the supply is shown above UVLO rise, then `t_wake`, configuration with read-back, calibration, `drive`. The program claims no timer, so its generated panic path lowers ENABLE with no input shown low (`C53721 sleep_with_inputs_high`, allowed in both runs).

Refused, `C53720 driver_bringup_sequence`: `init { en.set(true); }` (src/t.qz)

Fix: `init { await board.v_bus.read() > 6V; en.set(true); wait drv.t_wake.hi; drv.configure(readback: all); }` (src/t.qz)
