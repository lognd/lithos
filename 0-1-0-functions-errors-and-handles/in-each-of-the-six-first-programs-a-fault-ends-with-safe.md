+++
id = "01MAP508JS5MST8GW2FVR21G73"
title = "In each of the six first programs a fault ends with safe pins, a record and a reset"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YX919MGZ6J50V76FXNVD"
reporter = "logandapp"
created = "2026-12-25T08:27:42Z"
updated = "2026-12-25T08:27:42Z"
idempotency_key = "plan-1-0-E-122"
aliases = ["plan E-122"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/tests/examples.rs", "crates/quartzite/qz/tests/image_selfcheck.rs", "examples/*/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP4ZW7EVWABJGAPQY4JZ0DM"

[[links]]
kind = "blocked-by"
target = "01MAP502442TGRJTHFQTJ6A4HB"

[[links]]
kind = "blocked-by"
target = "01MAP5037M6XATQBWRXF2EDEEZ"

[[acceptance]]
text = "For blinky, button, hello, hello_blink, fade and adc_batt the emulator starts at the panic path of the image: the stores are the safe levels of all driven pins, the record and the reset request, in this order, and nothing else."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3; 23.5.

Red test: qz::examples::a_fault_in_each_first_program_ends_safe.

Emu::run_entry starts at any function address, so the test needs no model of exceptions. The expected stores are written by hand from each board file.
