+++
id = "01MAP55ENF8V2MM0PRNZ512BPQ"
title = "pico_adc filters its samples with a function that is written in C"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:32Z"
updated = "2026-12-25T08:30:32Z"
idempotency_key = "plan-1-0-V-128"
aliases = ["plan V-128"]
labels = ["1.0", "area-v", "creates:examples/pico_adc/**"]
scope = [".github/workflows/ci.yml", "examples/pico_adc/**"]

[[links]]
kind = "blocked-by"
target = "01MAP54E3A4NC78SCZES1CFRY5"

[[links]]
kind = "blocked-by"
target = "01MAP559GJP0K7MT3P569DE1JP"

[[acceptance]]
text = "The C source, the object file and the command that made it stand in examples/pico_adc; CI builds the object again and compares the bytes. The program passes its tests and the release gate with one counted `unsafe`."
bound = false
+++

Part of: C code of a vendor is linked under a written contract.

Rules: 41.10a.

Red test: qz::extern_c::pico_adc_passes_with_its_c_filter.

Rulings: V-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

This is the reference program that keeps the C contract in 1.0: without it no program needs the section (rule P). The Cortex-M0+ has no saturating instructions, so the filter has to clamp in C.
