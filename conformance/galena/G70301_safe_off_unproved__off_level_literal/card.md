# G70301 `safe_off_unproved`, cause: a literal `off_level` that differs from the net's `off:`

Status: current

Second case of `G70301 safe_off_unproved` (lithos 11.11 directory rule 3, qualifier `off_level_literal`), ticket F8NM0X9: 6.10 lists several causes of one code and the first case (A12) shows one. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct. Rule: 6.10 Safe-off level and 6.11.1.3: `std.half_bridge#(off_level:)` binds the gate net's `off:` level (here low); a differing literal is refused. The `message_contains` values are tokens of the refusing line, because the template (`<cause>`) states no wording (finding F-G05 in docs/spec_review). Nothing was run: no galena compiler exists yet, and the cuprite fixtures are as for A12.
