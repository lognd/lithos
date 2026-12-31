+++
id = "01MANV4ENKVPGW253MGAH5QKSQ"
title = "R5-2 reader: every scope of the file is read, what a module may hold and name, inherited, nc is a place"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:13Z"
updated = "2026-12-31T17:47:49Z"
idempotency_key = "designer-r5-2"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**", "changelog.d/01MANV4DC6EEQ8DH3Z8AH5QKSQ.changed.md"]

[[links]]
kind = "blocked-by"
target = "01MANV4DC6EEQ8DH3Z8R5NNEBY"

[[acceptance]]
text = "a module whose port has no record, or a record with no transient, is read; an entry of a body that is not read stops the run as not built and is never stepped past"
bound = true

[[acceptance]]
text = "in every module of the file, placed or not, a member that names no pin, no role or nothing of its scope is R20201 name_unresolved, and so is a name in an entry or a clause that the module does not declare; the roles of a proto of the file count"
bound = true

[[acceptance]]
text = "a test runs the refuse sides of C53137_*, C53141_suffix_on_port_role, C53135_reach_into_block__port_on_a_connector, C53117_boot_incomplete__given_twice, R20201_name_unresolved__axis_of_the_board and R20201_name_unresolved__name_of_the_board_in_a_module; C53146_pin_in_two_nets__nc leaves NOT_RUN; inherited is read as a net type"
bound = true
+++

Rules: 7.3 Names, pins and instances, What a module may hold (a list; everything else is refused, and what a module names it declares). tests/module_ports.rs: a_role_the_proto_does_not_have_stays_not_built expects R20201 now, a_port_with_no_role_word_stays_not_built C50104. Red tests: names_are_resolved_in_a_module_no_board_places; module_port_without_transient_is_read; refuse_sides_of_release_5_reader.

Standalone: Release 5 of the designer: cuprite modules are expanded
