+++
id = "01MAP511P1K4RESH39EBN152P2"
title = "Shunt, amplifier and divider turn currents and voltages of the model into pin voltages"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:08Z"
updated = "2026-12-25T08:28:08Z"
idempotency_key = "plan-1-0-V-025"
aliases = ["plan V-025"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/chain.rs", "creates:crates/quartzite/quartzite-world/tests/chain.rs"]
scope = ["crates/quartzite/quartzite-front/src/board/transfer.rs", "crates/quartzite/quartzite-world/src/chain.rs", "crates/quartzite/quartzite-world/tests/chain.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP50W811H7X4V8J2WGZ4BZ7"

[[acceptance]]
text = "10 A in phase a put shunt times gain plus bias on the pin of i_a, after the delay of the amplifier and clipped at its rails. The stages come from the `sense_chain` rows of the netlist; a stage without a model is named."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 12.2; lithos 14.5.4.

Red test: quartzite-world::chain::ten_ampere_put_the_right_voltage_on_the_pin.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Offset, gain error and bandwidth are bands: the model takes nominal values, the crate test takes their ends. board/transfer.rs reads the chain rows; use its numbers, not its formula.
