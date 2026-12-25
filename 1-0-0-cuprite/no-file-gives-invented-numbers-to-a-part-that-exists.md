+++
id = "01MAP55RABFCHHHT93YKB0PAA0"
title = "No file gives invented numbers to a part that exists"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:42Z"
updated = "2026-12-25T08:30:42Z"
idempotency_key = "plan-1-0-U-198"
aliases = ["plan U-198"]
labels = ["1.0", "area-u"]
scope = ["conformance/cuprite/_fixtures/pkgs/**", "conformance/cuprite/*/*/src/*.cup", "examples/*/board/*.cup", "examples/*/pkgs/*/facets.cupp", "docs/spec/cuprite/7_19_complete_example.md"]

[[links]]
kind = "blocked-by"
target = "01MAP500QDJT29V6F07FXMN8SJ"

[[links]]
kind = "blocked-by"
target = "01MAP5137GNVZY5MQQQ0CREYX6"

[[links]]
kind = "blocked-by"
target = "01MAP5393Q5JYHFVXWZ00F5XX7"

[[links]]
kind = "blocked-by"
target = "01MAP539DPM9DEKBGTDH78TE25"

[[acceptance]]
text = """Part files with made-up values have a name that no maker uses (`fx_driver_3ph_spi` for `drv8323rs`, `fx_imu_9axis` for `bno055`) in examples and fixtures alike; a test refuses `maker: "fixture"` under a package with a maker's name; every case and example checks as before."""
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.3b What a facet row is worth.

Red test: cuprite-front::real_parts::no_maker_package_holds_a_fixture.

Rulings: U-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

A script renames; the hashes in golden files change. Do it before the tutorial shows these names. The headers of the files say that the values are invented, the names do not.
