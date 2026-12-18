Q25513 duty_out_of_range
Duty3 field below zero on a plain Pwm3
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L582); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a `Duty3` whose field `a` has a negative lower bound on a plain `Pwm3`; names field `a`. Accept: the field ends in `.sat`.
