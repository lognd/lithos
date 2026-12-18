Q25513 duty_out_of_range
Duty3 field above max on a plain Pwm3
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L582); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a `Duty3` whose field `b` has interval above `max` written to a plain `Pwm3`; the message names the field `b`, the interval and the bound. Accept: the field ends in `.sat` into `0..=2^f`.
