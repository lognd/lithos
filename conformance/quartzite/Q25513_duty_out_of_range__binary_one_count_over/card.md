Q25513 duty_out_of_range
binary fixed duty one count over 100%
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L580); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a duty of type `fixed<int<0..=8193>, frac: 13>` (`0..=1.000122`) on a plain `Pwm`; no near miss is accepted. Accept: `fixed<int<0..=8192>, frac: 13>`.
