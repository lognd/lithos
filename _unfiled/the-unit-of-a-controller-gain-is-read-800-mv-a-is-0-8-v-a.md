+++
id = "01MAP1ZKJ0H7SQ9RP0J48TM813"
title = "The unit of a controller gain is read: 800[mV/A] is 0.8[V/A], and a gain of the wrong kind is refused"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
reporter = "logandapp"
created = "2026-12-25T07:34:55Z"
updated = "2026-12-25T08:48:34Z"
idempotency_key = "designer-bug-gain-unit"
labels = ["quartzite", "1.0", "standalone", "creates:design/model.grmb"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/tests/**", "crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/tests/**", "crates/quartzite/quartzite-front/Cargo.toml", "crates/quartzite/quartzite-mid/Cargo.toml", "Cargo.lock", "crates/quartzite/quartzite-front/src/types.rs", "design/model.grmb"]

[[acceptance]]
text = "bldc_esc with kp: 800[mV/A], ki: 1200000[mV/(A*s)] and limits: -12000mV..=12000mV has the bytes of the example as it stands"
bound = true

[[acceptance]]
text = "kp: 0.8[A/V], kp: 0.8[V], ki: 1200[V/A], limits: -12A..=12A and aw: back_calc(0.5s) are each R25301 at the value, and the message prints both units"
bound = true
+++

regolith-units parse_unit gives scale and dimension of a bracketed unit; the reader stores the value in base units with its dimension. With Q the unit of the error and U that of the output: kp is U/Q, ki is U/(Q*s), kd is U*s/Q, limits are U, back_calc is 1/s. Red test: a new one in quartzite-mid/tests with the five wrong and the three right values.

Standalone: a motor would run with a gain 1,000 times too large, and nothing says so
