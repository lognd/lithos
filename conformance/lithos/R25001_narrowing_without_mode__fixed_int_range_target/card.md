### R25001 narrowing_without_mode
Status: current

Rule: `fixed<int<lo..=hi>, frac: f>` is a `fixed` type whose mantissa holds exactly `lo..=hi` at the scale `2^-f` (8.1, N14-L580..L585); a store of a wider mantissa interval narrows and needs a range word (3.1 rule 3). Refuse: `y = x.to(fixed<int<0..=8192>, frac: 13>)` of a `fixed<i16, frac: 13>` (mantissa -32768..=32767), `R25001 narrowing_without_mode` at the value. Accept: `x.to(fixed<int<0..=8192>, frac: 13>, .sat)`, the result interval is exactly `0..=8192` (value 0 to 1).

Run by `crates/quartzite/quartzite-front/tests/fixed_int_range.rs` on the board of `examples/blinky`: each side is that firmware with its task replaced.
