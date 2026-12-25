### Q25517 pct_form_not_built
Status: current

Rule: `.trunc` is a rounding word into a decimal scale only for a source whose mantissa interval is non-negative, where it is `.floor` (same value, same result interval); a source interval with a negative mantissa stored into a decimal scale with `.trunc` is refused, naming `.trunc` of a possibly negative value (quartzite 8.1, N14-L584 as amended by N14-L642). Case: `fixed<int<-1..=8192>, frac: 13>` into `pct<u8>`; `0..=8192` is accepted, with result interval `0..=100`.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: fixed<int<-1..=8192>, frac: 13>) -> pct<u8> { x.to(pct<u8>, .trunc) }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:55`.

Fix (`accept/`): narrow the source interval to `0..=8192`, or write `.round, .sat` (a rounding word with a range word) instead of `.trunc`.

A `fn` body case: no board and no preamble.
