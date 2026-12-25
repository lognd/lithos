+++
id = "01MAP54QTQ89CVN916CWCMV61J"
title = "The functions of a C object become part of the image with their tables and data"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:09Z"
updated = "2026-12-25T08:30:09Z"
idempotency_key = "plan-1-0-B-121"
aliases = ["plan B-121"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/import.rs", "creates:crates/quartzite/quartzite-link/tests/import.rs"]
scope = ["crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/quartzite-obj/src/validate.rs", "crates/quartzite/quartzite-link/src/import.rs", "crates/quartzite/quartzite-link/tests/import.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[acceptance]]
text = "A filter that gcc and clang compiled for Cortex-M4F and Cortex-M0+, with a table, static data and an inner call, is linked from `.o` and from `.a`; in the emulator it gives the values of the host build for 1,000 inputs. Only what the called function reaches is in the image, marked `foreign` with the hash."
bound = false
+++

Part of: A C function is linked under the same checks as our own code.

Rules: 29.5.2; 41.10a.

Red test: quartzite-link::import::a_c_filter_gives_the_values_of_the_host.

`import_elf` refuses all today. clang needs five kinds of relocation in placed sections for such code (tried): ABS32, THM_CALL, THM_JUMP24, THM_MOVW_ABS_NC, THM_MOVT_ABS. Unwind tables, comments, attributes and debug sections are left out.
