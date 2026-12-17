# G70305 `idle_level_literal`, cause: a watchdog `idle_level` literal that differs from the net's pull

Status: current

Case of `G70305 idle_level_literal` (formerly a cause or note of `G70301 safe_off_unproved`; split by decision GA-66), ticket F8NM0X9: 6.10 lists the causes; each is its own code since decision GA-66. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct. Rule: 6.11.1.4: `idle_level` binds the heartbeat net's pulled level read through the pin binding (here low); a differing literal is refused. The `message_contains` values are tokens of the refusing line, because the template (`<cause>`) states no wording (finding F-G05 in docs/spec_review). Nothing was run: no galena compiler exists yet, and the cuprite fixtures are as for A12.
