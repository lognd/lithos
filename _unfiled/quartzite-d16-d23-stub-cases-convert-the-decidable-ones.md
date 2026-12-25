+++
id = "01M9YWPJPTZY8Q881PFGGTRGHM"
title = "quartzite D16..D23 stub cases: convert the decidable ones"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-16T07:40:04Z"
updated = "2026-12-25T06:41:06Z"
scope = ["crates/quartzite/qz/tests/pwm_cases.rs", "crates/lithos/lithos-conformance/tests/corpus.rs", "changelog.d/*", "docs/notes/d16_d23_cases_*.md", "conformance/quartzite/Q25304_int_runtime_slash__fixed_runtime_divisor/**", "conformance/lithos/R25009_fixed_precision_lost__inexact_constant_divisor/**", "conformance/lithos/R25301_kind_mismatch__body_sum_of_two_dimensions/**", "conformance/lithos/R25201_dimensionless_literal__body_bare_offset/**", "conformance/lithos/R25001_narrowing_without_mode__accumulate_no_range_word/**", "conformance/lithos/R25009_fixed_precision_lost__return_of_product/**", "conformance/lithos/R25001_narrowing_without_mode__constructor_field/**", "conformance/lithos/R25401_uncertainty_dropped__fn_auto_into_plain_result/**", "conformance/lithos/R25401_uncertainty_dropped__ferr_alone_is_not_a_bound/**", "conformance/quartzite/Q45302_index_may_be_out_of_range/**", "conformance/quartzite/Q25505_fixed_scales_mixed__max_operands/**", "conformance/lithos/R25001_narrowing_without_mode__sin_into_i16/**", "conformance/lithos/R25001_narrowing_without_mode__pid_error_too_wide/**", "docs/spec/DECISIONS.md", "crates/quartzite/quartzite-front/src/items/fnbody.rs"]

[[acceptance]]
text = "the twelve stub cases with a refuse and an accept source are full cases decided by qz check on the bldc_esc workspace"
bound = true

[[acceptance]]
text = "the case runner test refuses each refuse side at its stated place and accepts each accept side"
bound = true

[[acceptance]]
text = "a case the toolchain cannot decide stays a stub and a note names its missing feature"
bound = true

[[acceptance]]
text = "corpus.rs asserts the new stub count"
bound = true
+++
