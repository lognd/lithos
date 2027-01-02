R25223 int_width_invalid
a fixed<.., frac: n> whose first argument is wider than 64 bits; not waivable
fix: keep the stored integer at 64 bits or less

Refuse: `fixed<i70, frac: 30>` (70 bits) at 1:9, alone (no second code).
Accept: `fixed<i64, frac: 30>` (64 bits).
