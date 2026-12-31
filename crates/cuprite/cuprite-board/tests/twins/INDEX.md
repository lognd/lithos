# Twins: a modular board and the flat board it means

The acceptance test of the expansion: for each directory, `board_netlist` of `modular.cup` and of `flat.cup` have
the same values, order included, when `__` in a name of `flat.cup` is read as `.` (`h_phys` and the hash of the
source aside), and both print the same findings. Each `flat.cup` was run with `cup` of main f55f177: exit 0.

| Directory | What it holds |
|---|---|
| `h01_two_channels` | one module placed twice, one parameter |
| `h02_two_levels` | a module that places another twice and hands its parameter on; nets with and without an outside |
| `h03_source_inside` | a rail of the board fed by a regulator inside a module, and one fed through a resistor inside a module |
| `h04_open_roles` | a role in `nc` outside: the pin alone behind it is `nc`; a role in `nc` inside |
| `h05_optional_role` | the optional `gnd` of a Signal port, used on both sides |
| `h06_two_roles_one_net` | two roles that one net inside holds stand on one net outside |
| `h07_connector_inside` | a port that a module puts on a connector is a port of the flat board under its path |
| `h08_inherited` | `inherited` inside on nets that the board calls push_pull, analog, rail and ground |
| `h09_boot_inside` | `boot` and a test point stand in the module that holds the part |
| `h10_names_in_entries` | a star point, two claims, a test point and a `parasitic` line inside, on nets that the board calls otherwise; `sup.v` is the voltage of a port |
| `h11_open_with_a_test_point` | a role in `nc` outside whose net inside has one pin and a test point: the net stays, under its own name |
| `h12_supply_not_used` | a power mux whose second input is in `nc`: what was a rail is a net of type `analog` |
| `h13_order` | what a net inside holds stands where its role stood, two levels deep |
| `h14_safe_inside` | `safe` written inside holds for the net of the board |
| `h15_two_outputs_of_one_rail` | two output ports on one rail inside, both on one rail outside |
| `h16_parameter_everywhere` | a parameter in a part, with a tolerance behind it, and in a `parasitic` line |
| `h17_two_alike_on_one_net` | one module placed twice on one net whose way out is in `nc`: two pins, so the net stays |
| `h18_two_star_points` | a star point in the module and one on the board: the bonds of the board come first in the netlist |
| `h19_copper_in_two_modules` | two sensor blocks on one bus, each with a `parasitic` line for its own traces: the lines name one net and add |
| `h20_boot_from_outside` | the board writes the `boot` record of a part inside, by its path |
| `h21_clause_names_a_pin_inside` | `arbitrated_by` on a rail inside names a pin of the module |
| `r01_fold_3` | random: 4 modules, 2 levels, 27 parts |
| `r02_fold_5` | random: 7 modules, 3 levels, 21 parts |
| `r03_fold_8` | random: 5 modules, 3 levels, 15 parts, one module placed twice |
| `r04_fold_9` | random: 6 modules, 3 levels, 22 parts |
| `r05_fold_13` | random: 7 modules, 4 levels, 12 parts |
| `r06_fold_15` | random: 5 modules, 3 levels, 15 parts, one module placed twice |
| `r07_fold_16` | random: 8 modules, 4 levels, 21 parts, one module placed twice |
| `r08_fold_31` | random: 2 modules, 2 levels, 6 parts, one module placed twice |
| `r09_fold_51` | random: 14 modules, 4 levels, 24 parts, one module placed twice |
| `r10_fold_65` | random: 13 modules, 4 levels, 29 parts, one module placed twice |
| `r11_fold_68` | random: 9 modules, 4 levels, 23 parts, one module placed twice |
| `r12_fold_69` | random: 4 modules, 3 levels, 27 parts, one module placed twice |
| `x_adc_batt` | `examples/adc_batt` with 7 parts moved into 2 modules, 2 levels; run it in a copy of that example |
| `x_apogee_fc` | `examples/apogee_fc` with 12 parts moved into 2 modules, 2 levels; run it in a copy of that example |
| `x_bldc_esc` | `examples/bldc_esc` with 4 parts moved into 2 modules, 2 levels; run it in a copy of that example |
| `x_grow_node` | `examples/grow_node` with 13 parts moved into 2 modules, 2 levels; run it in a copy of that example |
| `x_quad_fc` | `examples/quad_fc` with 19 parts moved into 2 modules, 2 levels; run it in a copy of that example |
