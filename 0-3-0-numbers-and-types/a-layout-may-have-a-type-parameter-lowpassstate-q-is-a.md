+++
id = "01MAP5222H9S8S4K8KF37V34QA"
title = "A layout may have a type parameter: `LowpassState<Q>` is a layout for each type that is put in"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:41Z"
updated = "2026-12-25T08:28:41Z"
idempotency_key = "plan-1-0-N-091"
aliases = ["plan N-091"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/tests/type_parameters.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/type_parameters.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5201SDDB0S9N2S3VXJA8M"

[[acceptance]]
text = "`layout LowpassState<Q> { y: Q, primed: bool }` is used as `LowpassState<V<fixed<i16, frac: 11>>>` in a static, a parameter and a constructor; the same layout with another type is another type; a field whose type does not exist for the given type is refused at the use, and the message names both places."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1; 15.1.

Red test: quartzite-front::type_parameters::a_layout_is_built_for_each_type.

Ruling E-Q9, F-Q5: the library is written in quartzite. Checked after the type is put in, like the functions of E-021; no constraints on Q.
