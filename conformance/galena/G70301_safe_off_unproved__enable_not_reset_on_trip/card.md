# G70301 `safe_off_unproved`, cause: an `enable` field not reset by the watchdog trip

Status: current

Second case of `G70301 safe_off_unproved` (lithos 11.11 directory rule 3, qualifier `enable_not_reset_on_trip`), ticket F8NM0X9: 6.10 lists several causes of one code and the first case (A12) shows one. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct. Rule: 6.10 Safe-off level and 6.11.1.4: the `enable` field of a bridge whose PWM is RTL is `reset_on <wd>.trip`; a field that is not reset by its watchdog's trip is the same refusal as no field. The `message_contains` values are tokens of the refusing line, because the template (`<cause>`) states no wording (finding F-G05 in docs/spec_review). Nothing was run: no galena compiler exists yet, and the cuprite fixtures are as for A12.
