Q25513 duty_out_of_range
binary fixed duty over the channel max
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L580); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: `fixed<int<0..=4096>, frac: 13>` (`0..=0.5`) on a `Pwm` whose `max:` is `40%`; the message names the bound `40%`. Accept: the same value with `max: 50%`.
