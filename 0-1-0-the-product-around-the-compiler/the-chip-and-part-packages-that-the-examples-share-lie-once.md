+++
id = "01MAP4Z1NM4RZGG1T17A81VB30"
title = "The chip and part packages that the examples share lie once, in `packages/`"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:02Z"
updated = "2026-12-25T08:27:02Z"
idempotency_key = "plan-1-0-D-022"
aliases = ["plan D-022"]
labels = ["1.0", "area-d", "creates:packages/**"]
scope = ["examples/*/pkgs/**", "examples/*/lithos.toml", "crates/quartzite/qz/tests/examples.rs", "packages/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z04N2TPWFFH7NHW6D33C"

[[acceptance]]
text = "lib.st, lib.arm, lib.ti, lib.generic, lib.jst, lib.bosch and lib.tag_connect are gone from examples/*/pkgs. All nine programs check and build; an image that changes is named in the commit with the row that changed it. Two directories for one package name fail a test."
bound = false
+++

Part of: Every package lies once in the repository and travels inside the program.

Rules: lithos 10.2.

Red test: qz::examples::no_package_has_two_directories.

53 copies today. lib.st and lib.arm have 6 different contents each and contradict: theta_jp is 0.05[W/K] in blinky and 20[K/W] in bldc_esc. Take the union; the data sheet decides. Area U rewrites these files next: do this first of all.
