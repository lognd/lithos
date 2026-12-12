# 7.11 Power budget by mode

Up: [cuprite](README.md) | Prev: [7.10 Inline versus producer](7_10_inline_versus_producer.md) | Next: [7.12 Single-source netlist, Supply and select](7_12_netlist_demand_select.md)

For each rail and each power mode:

```
sum(load_max over members in that mode) <= source_capability * derating
```

Loads are taken at their maximum by default (the superset rule); a typical current cannot be written into a budget. The budget is relaxed in exactly one way: a `never_both(..)` claim that a firmware or RTL program proves. Such a claim is a debt, not an assertion: the board gets the smaller budget now, and the named program must prove it before release. Here `derating` is the factor the board's derating policy gives the source, read as `derating.current(<source>)`. The board header names a policy pack or `none` (`derating: lib.policy.org_derating_v2;`, 7.19). A derating pack is a `std.tables` package of factors keyed by part class (the facet header `class`, [7.3b](7_3b_facet_files.md#header)); a factor may be a `Band` over temperature read at the part's `temp_assumed` and rating kind (`voltage`, `current`, `power`, `temperature`); the budget reads the `current` factor of the source, and E5, E6 and E7 (7.5) compare against each rating multiplied by the factor of its kind; `none` is factor 1 for every key; a part whose class the pack does not key is `unproved: missing_fact derating.<kind>(<part>)` (decision Q240). Rationale: one board-wide scalar cannot derate a capacitor's voltage and a regulator's current differently, and a mandatory header field must change what the rules compare against.

| Rail | Mode run | Mode sleep | Source limit | Result |
|---|---|---|---|---|
| `v3v3` | `u2.run` + `u3.normal` + pulls, all at max | `u2.stop1` + `u3.suspend` | `u1.out.i_max` * derating | `proved` or `refuted` with the summed loads as witness |

Other budget items:

| Item | Rule |
|---|---|
| Inrush | `C_total * dV/dt` from the source's soft-start fact, as a `Band<A>` over time, against the source's current limit (its `i` band, or its `i_pulse` rating for the pulse window, which is what carries a motor-start inrush above the continuous `i`), the upstream port's `i` band and every protective device's trip curve (7.8) |
| Rail load | `rail.i_load` is a `Band<A>`: the sum of the member pin current bands of the rail at the case point (one power mode, one corner), loads at their maximum as above; `require budget: v3v3.i_load <= u1.out.i_max over power_mode;` is the budget row written as a claim |
| Exclusivity | `require exclusive_imu: never_both(u3.normal, u2.stop1) proved_by quartzite:sensor_fw;` exports the claim; the proof returns as a `proof` carry and `lithos check` refuses release until it exists |
| Arbitration | a net with two enableable drivers states `arbitrated_by quartzite:sensor_fw`; the named product proves it |
| Battery life | cuprite authors the cell (the `capacity` field of the port, `j1.capacity`, from the cell facet) and `require battery_life: battery_life(<port>) >= <dur> proved_by ..;` (`proved_by` names the product that proves the claim); quartzite's energy ledger (the cell-port current bands `j1.i_draw` from `power_modes` over an authored mission profile, quartzite 27.1) returns the proof carry. Worked: `j1.i_draw` in run is 25.0mA..=103.1mA and in sleep up to 0.29mA at the cell port (7.19; run is the rail band 31mA..=78mA, which includes the board-level loads, the LED 1.4mA and both bus pull-ups low 3.1mA, 4.5mA at 3.366V, so 73.5mA of it is the parts and `r_ledpd` (0.04mA); carried at V_rail 3.220V..=3.366V (the power-save window, which applies in run because `u1.ps` is tied low, 7.19) through eta 0.85..=0.95 and Iq 0.02mA..=0.05mA: the high end at V_cell 3.0V is 3.366 x 78 / (0.85 x 3.0) = 102.96, so 102.96 + 0.05 + 0.0021 = 103.01mA, printed 103.1mA, the low end at 4.2V is 3.220 x 31 / (0.95 x 4.2) + 0.02 = 25.04mA, printed 25.0mA; the high end already includes the battery divider, which bypasses the regulator, at its 2.1uA draw at 4.2V (about 1.5uA at 3.0V, so the term is conservative there), and at the low end the divider adds 0.0021mA, below the printed digit). The ledger charges every residency its power mode's band plus the top current (quartzite 27.1): 103.1 + 103.1 = 206.2mA in `run`, 0.29 + 103.1 = 103.39mA in `sleep`. On the lower bound of `capacity: 1900mAh..=2000mAh` (the cell facet's 25degC band; capacity derating over temperature is not a v0 check, decision Q421) it proves at most 1900 / 103.39 = 18.38h for a unit that only sleeps, and the 27.1 example `duty` over 720h (`boot` and `active` in `run`, `standby` in `sleep`) needs 0.72h x 206.2mA + 7.2h x 206.2mA + 712.08h x 103.39mA = 75255.0552, printed 75255.1mAh, so the 7.19 board exports no `battery_life` (decision N14-Q113) |
| Dissipation | each part's dissipation per power mode, computed at its `temp_assumed` row's `limit.hi`, is published only inside that row as `bounds.heat` (CU-B4, 7.3; CANON K61); fluorite proves the row and E7 (v0.5, 7.5) reads it; cuprite owns no thermal model and exports no separate dissipation carry |

