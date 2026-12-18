Q25513 duty_out_of_range
Duty3 field over the Pwm3 max
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L582); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `std.pwm3(.., max: 88%)` with a `Duty3` field interval `0..=1` (above `88%`); names the bound `88%`. Accept: fields inside `0%..=88%`.
