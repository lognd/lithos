+++
id = "01MA6K6MVBH38P2GJ9FAFNEXC5"
title = "esc example packages equal fixtures; repo_root found at run time"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
class = "expedite"
points = 3
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-19T07:28:00Z"
updated = "2026-12-25T06:47:26Z"
scope = ["examples/bldc_esc/pkgs/**", "crates/quartzite/quartzite-corpus/**", "crates/quartzite/qz/tests/**", "conformance/quartzite/_fixtures/bldc_esc/**"]

[[acceptance]]
text = "qz examples the_esc_packages_equal_the_conformance_fixtures passes and the full workspace nextest is green; repo_root() resolves the workspace root at run time and fails closed with a message when no workspace Cargo.toml is found"
bound = true
+++
