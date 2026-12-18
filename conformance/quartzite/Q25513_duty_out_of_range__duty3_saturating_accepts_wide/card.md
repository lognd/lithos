Q25513 duty_out_of_range
Saturating Pwm3 takes a wide Duty3
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L582); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: a `Duty3` of any field interval written to `Saturating<Pwm3>`; no interval check, clamp plus face (N14-L581, N14-L582).
