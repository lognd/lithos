+++
id = "01MAMAKXWRVCF6Q2P6RNW7ACA9"
title = "cuprite netlist reads module instance port roles"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
reporter = "logandapp"
created = "2026-12-24T15:27:20Z"
updated = "2026-12-24T15:27:24Z"
scope = ["crates/cuprite"]

[[acceptance]]
text = "A member <inst>.<port>.<role> of a module instance with a known proto role is placed in a net; an instance role left in no list is C50101 unconnected_pin; unknown forms stay not_built; cases C50101_unconnected_pin__module_signal_role and C53135_reach_into_block__port_role run"
bound = false
+++
