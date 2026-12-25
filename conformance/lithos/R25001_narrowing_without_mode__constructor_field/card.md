### R25001 narrowing_without_mode
Status: current

Rule: each field of a constructor call is a store and needs its range word (quartzite 3.1, D19, N14-Q298). Ruling D19.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pair(a: A<fixed<i16, frac: 11>>, b: A<fixed<i16, frac: 11>>) -> Dq<A<fixed<i16, frac: 11>>> { return Dq(d: a + b, q: a - b); }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:105`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn pair(a: A<fixed<i16, frac: 11>>, b: A<fixed<i16, frac: 11>>) -> Dq<A<fixed<i16, frac: 11>>> { return Dq(d: (a + b).to(A<fixed<i16, frac: 11>>, .sat), q: (a - b).to(A<fixed<i16, frac: 11>>, .sat)); }
```

The first field is reported; one diagnostic per store, and the run stops at the first.
