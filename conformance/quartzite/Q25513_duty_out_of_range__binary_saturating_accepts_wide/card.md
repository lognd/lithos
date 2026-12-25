Q25513 duty_out_of_range
Saturating handle takes a wide binary fixed duty
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L580); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: a `fixed<i16, frac: 13>` duty (`-4..=3.99987`) written to `Saturating<Pwm>`; no interval check, the clamp is emitted and the face reports `saturated_low` or `saturated_high` (N14-L581).
