Q25513 duty_out_of_range
a run-time binary fixed duty on a plain Pwm whose interval leaves 0%..=max
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L580); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `brake.duty(f)` on a plain `Pwm` with `f: fixed<i16, frac: 13>` (interval `-4..=3.99987`); the message names the interval, the bound and the fix. Accept: the value ends in `.to(fixed<int<0..=8192>, frac: 13>, .round, .sat)`.
