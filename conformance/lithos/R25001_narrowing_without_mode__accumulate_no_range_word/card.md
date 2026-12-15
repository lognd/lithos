### R25001 narrowing_without_mode
Status: stub

Rule: a two-word accumulate narrowed with a rounding word and no range word (quartzite 8.1, D18, N14-Q297). Ruling D18.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn rot(a: A<fixed<i16, 11>>, b: A<fixed<i16, 11>>, t: rot2<u16>) -> A<fixed<i16, 11>> { (a * cos(t) + b * sin(t)).to(A<fixed<i16, 11>>, .round) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:89`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn rot(a: A<fixed<i16, 11>>, b: A<fixed<i16, 11>>, t: rot2<u16>) -> A<fixed<i16, 11>> { (a * cos(t) + b * sin(t)).to(A<fixed<i16, 11>>, .round, .sat) }
```

The sum is `-2^31..=2^31` (two words by one count); shifted by 15 it is `-65536..=65536`.

Value vectors (to be written as `conformance/quartzite/_toolchain/e2e/body_accumulate_two_word/`): the accept body on `(a, b, t) -> result`: `(2048, 0, 0) -> 2048`; `(1000, 0, 8192) -> 707`; `(-1000, 0, 8192) -> -707`; `(24576, 24576, 8192) -> 32767` (the sum is `1138900992`, shifted `34757`, clamped); `(-32768, -32768, 8192) -> -32768`. With `cos(8192) = sin(8192) = 23171`, `cos(0) = 32768`. Refuse side of the same directory, `lir`-free: a `let` of the unnarrowed sum (`let w = a * cos(t) + b * sin(t);`) is refused as not built (exit 3), by name.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
