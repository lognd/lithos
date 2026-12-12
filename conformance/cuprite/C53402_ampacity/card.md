Status: current

Rule: Protection check (7.9, 7.2): a conductor's ampacity covers the current through it; fixture `fx_cable_2c_22awg` carries 7A, below the 12A the motor port draws; `fx_cable_2c_12awg` carries 20A.

Refused, `C53402 ampacity`: `cable c1: fx_cable_2c_22awg { length: 1.2m +/- 5cm }` (src/power_harness.cup)

Fix: `cable c1: fx_cable_2c_12awg { length: 1.2m +/- 5cm }` (src/power_harness.cup)
