# G70301 `safe_off_unproved`, cause `off_check_refuted`

Status: current

Case of `G70301 safe_off_unproved` (lithos 11.11 directory rule 3, qualifier `off_check_refuted`), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). Rule: the off-proof `outputs == off_level while (kill or not enable or in reset)` is `refuted(<witness>)` (6.10, 6.13 causes table); primary span the `std.half_bridge` instance (`src/main.gln:8:5`); witness field `cause` is `off_check_refuted`. The accepting source is the A12 accept source and its fixtures unchanged (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`).

The refusing source differs in one construct: the gate pins are driven by a register (so `G50401 output_unregistered` does not fire; a combinational `|` would) that ORs the bridge outputs with the two low duty bits. While `enable` is `.disabled` the duty field still holds a value, so a gate pin leaves `off_level` and the off-proof is refuted. Judgement call: the first sketch of the card (`gates = (..) | regs.duty[1:0]`) was combinational and sliced a `uq` without `.as_bits()` (6.2 slices only `bits<w>`), so the registered form replaced it. Nothing was run: no galena compiler exists yet, and the refutation needs the off-proof checker (a model checker run) to emit the witness; the case is runnable the day it does.
