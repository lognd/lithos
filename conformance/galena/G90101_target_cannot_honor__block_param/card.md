# G90101 `target_cannot_honor`, note `block_param`

Status: current

Case of `G90101 target_cannot_honor` (lithos 11.11 directory rule 3, qualifier `block_param`), decision GA-63 (D34, ticket ~ZDBBA96). Rule: 6.15 (Std modules in a block): `std.carrier#(f_pwm:, align:)` is a block-kit form; in a design with a board it is refused with the note `block_param` and the fix is `mode: <power mode>`. The accepting source is the A12 accept source and its fixtures unchanged; the refusing source differs in one construct (`f_pwm:` and `align:` for `mode:`). The cuprite `esc_f` fixture is as for A12. Nothing was run: no galena compiler exists yet.
