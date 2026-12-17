# G90109 `block_kit_param`, note `block_param`

Status: current

Case of `G90109 block_kit_param` (formerly a cause or note of `G90101 target_cannot_honor`; split by decision GA-66), decision GA-63 (D34, ticket ~ZDBBA96). Rule: 6.15 (Std modules in a block): `std.carrier#(f_pwm:, align:)` is a block-kit form; in a design with a board it is refused with the note `block_param` and the fix is `mode: <power mode>`. The accepting source is the A12 accept source and its fixtures unchanged; the refusing source differs in one construct (`f_pwm:` and `align:` for `mode:`). The cuprite `esc_f` fixture is as for A12. Nothing was run: no galena compiler exists yet.
