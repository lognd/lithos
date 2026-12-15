# G70301 `safe_off_unproved`, cause: two `role: .heartbeat` input ports

Status: current

Second case of `G70301 safe_off_unproved` (lithos 11.11 directory rule 3, qualifier `two_heartbeat_ports`), ticket F8NM0X9: 6.10 lists several causes of one code and the first case (A12) shows one. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct. Rule: 6.11.1.2 Panic path: the bridge module has exactly one `{ role: .heartbeat }` input port; two or more is refused (zero ports is the `no_supervision_root` path, a different outcome). The `message_contains` values are tokens of the refusing line, because the template (`<cause>`) states no wording (finding F-G05 in docs/spec_review). Nothing was run: no galena compiler exists yet, and the cuprite fixtures are as for A12.
