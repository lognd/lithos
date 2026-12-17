# G70310 `beat_source`, cause `beat_source`

Status: current

Case of `G70310 beat_source` (formerly a cause or note of `G70301 safe_off_unproved`; split by decision GA-66), decision GA-62 (D33, ticket ~ZDBBA96). Rule: 6.10 Safe-off level: the watchdog's `beat:` is the module's heartbeat port. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct: `beat:` takes a signal other than the heartbeat port. The witness field `cause` is `beat_source`. Nothing was run: no galena compiler exists yet. The cuprite fixtures are as for A12.
