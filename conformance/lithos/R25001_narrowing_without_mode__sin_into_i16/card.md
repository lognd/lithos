### R25001 narrowing_without_mode
Status: stub

Rule: `sin` of a `rot2<u16>` is `fixed<int<-32768..=32768>, 15>`, which does not fit `i16` (quartzite 14.3, D22, N14-Q301). Ruling D22.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn s(t: rot2<u16>) -> fixed<i16, 15> { return sin(t); }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:47`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn s(t: rot2<u16>) -> fixed<i16, 15> { return sin(t).to(fixed<i16, 15>, .sat); }
```

Value vectors (to be written as `conformance/quartzite/_toolchain/e2e/body_duty3_port/`, accept, emulator): `Duty3(a: 7168, b: 1024, c: -2365)` written to a `std.pwm3(.., max: 88%)` on a take of span 4250 gives compare values `3719, 531, 0` and the face set (channel c clamped); `Duty3(a: 4096, b: 4096, c: 4096)` gives `2125` three times, face clear. (`(7168 * 4250 + 4096) >> 13 = 3719`; `(1024 * 4250 + 4096) >> 13 = 531`.)

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
