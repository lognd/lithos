# G70308 `kill_not_trip`, cause `kill_not_trip`

Status: current

Case of `G70308 kill_not_trip` (formerly a cause or note of `G70301 safe_off_unproved`; split by decision GA-66), decision GA-62 (D33, ticket ~ZDBBA96). Rule: 6.9 (`panic_path`) and 6.10 Safe-off level: every `std.half_bridge` takes `kill: <wd>.trip`. The accepting source is the A12 accept source and its fixtures (the fabric fixture, cuprite `esc_f` carries, `carries/carries.toml`) unchanged; the refusing source differs from it in one construct: `kill:` takes a signal other than the watchdog's `trip`. The witness field `cause` is `kill_not_trip`. Nothing was run: no galena compiler exists yet. The cuprite fixtures are as for A12.
