Status: current

Rule: Protection check (7.9, 7.8): the drop along a path keeps the far port inside its band; at 8A the pack floor 18.0V less 8A x 120mohm (0.96V) less 8A x 2 x 20.5m x 6.1mohm/m (2.0V) is 15.04V, below the 16V `v_in` floor; with 2m (+/- 5cm) the cable drop is 0.2V and the port sees 16.84V.

Refused, `C53403 voltage_drop`: `cable c1: fx_cable_2c_12awg { length: 20m +/- 0.5m }` (src/power_harness.cup)

Fix: `cable c1: fx_cable_2c_12awg { length: 2m +/- 5cm }` (src/power_harness.cup)
