### R25009 fixed_precision_lost
Status: current

Rule: a `return` is a store: a product at a finer scale than the result type needs its rounding word (quartzite 3.1, D19, N14-Q298). Ruling D19.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn scale(a: A<fixed<i16, frac: 11>>, t: rot2<u16>) -> A<fixed<i16, frac: 11>> { return a * cos(t); }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:88`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn scale(a: A<fixed<i16, frac: 11>>, t: rot2<u16>) -> A<fixed<i16, frac: 11>> { return (a * cos(t)).to(A<fixed<i16, frac: 11>>, .round, .sat); }
```

Accept: the product is `-2^30..=2^30`, one word; shifted `-32768..=32768`, so `.sat` is live by one count (`-32768 * -32768`); with `.round` alone the case is `R25001 narrowing_without_mode`.
