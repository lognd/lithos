+++
id = "01MAMAKXWRVCF6Q2P6RNW7ACA9"
title = "cuprite netlist reads module instance port roles"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-24T15:27:20Z"
updated = "2026-12-25T06:49:19Z"
scope = ["crates/cuprite", "conformance/cuprite/C53135_reach_into_block/accept/src/board.cup", "conformance/cuprite/C53135_reach_into_block/card.md", "conformance/cuprite/_pending/C53135_reach_into_block__port_role/accept/src/board.cup", "conformance/cuprite/_pending/C53135_reach_into_block__port_role/card.md", "conformance/cuprite/reports/erc_incomplete_netlist/src/board.cup"]

[[acceptance]]
text = "A member <inst>.<port>.<role> of a module instance with a known proto role is placed in a net; an instance role left in no list is C50101 unconnected_pin; unknown forms stay not_built; cases C50101_unconnected_pin__module_signal_role and C53135_reach_into_block__port_role run"
bound = true
+++
