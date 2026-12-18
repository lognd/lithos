Status: current

Rule: E3 (7.5): a net no member states a bus limit for is named `pull_rise_time` as not checked, never refused and never silently passed. The accept side has the same 10kohm pull and capacitance but its members (`fx_i2c_odt`) state no `rise_time_max`: it compiles and `pull_rise_time` is on the not-checked list (tests/pull_rise.rs). The refuse side swaps in `fx_i2c_od`, which states 300ns.
