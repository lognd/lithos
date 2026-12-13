+++
id = "01M9PCFYJ5H616A63ZDFHZWYR5"
title = "Q26410/Q26414/Q26415 dft cases use Rust-style array type, not [N]T"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 1
reporter = "logandapp"
created = "2026-12-13T00:22:54Z"
updated = "2026-12-13T00:46:27Z"
scope = ["conformance/quartzite/Q26410_dft_sample_interval_missing", "conformance/quartzite/Q26414_dft_window_missing", "conformance/quartzite/Q26415_dft_norm_missing"]

[[acceptance]]
text = "cargo test -p regolith-syntax --test corpus passes"
bound = true
+++
