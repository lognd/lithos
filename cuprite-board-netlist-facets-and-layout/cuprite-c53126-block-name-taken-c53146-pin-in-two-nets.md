+++
id = "01MAKP12J5J4BNWZC5CFXVNTN3"
title = "cuprite: C53126 block_name_taken, C53146 pin_in_two_nets, C53131 module_recursive, C53135 reach_into_block, C53108 widened (N14-M243..M247)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-24T09:27:31Z"
updated = "2026-12-25T06:49:05Z"
scope = ["conformance/cuprite/C53108_module_param_missing/card.md", "conformance/cuprite/C53108_module_param_missing__twice/accept/src/board.cup", "conformance/cuprite/C53108_module_param_missing__twice/card.md", "conformance/cuprite/C53108_module_param_missing__twice/expect.toml", "conformance/cuprite/C53108_module_param_missing__twice/refuse/src/board.cup", "conformance/cuprite/C53108_module_param_missing__unknown/accept/src/board.cup", "conformance/cuprite/C53108_module_param_missing__unknown/card.md", "conformance/cuprite/C53108_module_param_missing__unknown/expect.toml", "conformance/cuprite/C53108_module_param_missing__unknown/refuse/src/board.cup", "conformance/cuprite/C53126_block_name_taken/accept/src/board.cup", "conformance/cuprite/C53126_block_name_taken/card.md", "conformance/cuprite/C53126_block_name_taken/expect.toml", "conformance/cuprite/C53126_block_name_taken/refuse/src/board.cup", "conformance/cuprite/C53131_module_recursive/accept/src/board.cup", "conformance/cuprite/C53131_module_recursive/card.md", "conformance/cuprite/C53131_module_recursive/expect.toml", "conformance/cuprite/C53131_module_recursive/refuse/src/board.cup", "conformance/cuprite/C53135_reach_into_block/accept/src/board.cup", "conformance/cuprite/C53135_reach_into_block/card.md", "conformance/cuprite/C53135_reach_into_block/expect.toml", "conformance/cuprite/C53135_reach_into_block/refuse/src/board.cup", "conformance/cuprite/C53146_pin_in_two_nets/accept/src/board.cup", "conformance/cuprite/C53146_pin_in_two_nets/card.md", "conformance/cuprite/C53146_pin_in_two_nets/expect.toml", "conformance/cuprite/C53146_pin_in_two_nets/refuse/src/board.cup", "conformance/cuprite/_pending/C53135_reach_into_block__port_role/accept/src/board.cup", "conformance/cuprite/_pending/C53135_reach_into_block__port_role/card.md", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/names.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/one_shot.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/cuprite/cuprite-board/tests/rail_source.rs", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/cursor.rs"]

[[acceptance]]
text = "Cases for C53126, C53146, C53131, C53135 and C53108 (unknown, twice) exist under conformance/cuprite; cuprite-board refuses each with its code at the case position and accepts the paired source; the C53135 port-role accept waits under conformance/cuprite/_pending with a card naming the gap"
bound = true
+++
