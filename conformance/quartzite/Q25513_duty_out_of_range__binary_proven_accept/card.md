Q25513 duty_out_of_range
proven binary fixed duty is accepted, clamp kept
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L580); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: `fixed<int<0..=8192>, 13>` on a plain `Pwm`, and the `.to(fixed<int<0..=8192>, 13>, .round, .sat)` fix of a `fixed<i16, 13>`; the run-time check asserts compare values 0, 4096 and 8192 for the three counts. The port clamp is still emitted and the report line says `interval proven: yes; clamp kept` (N14-L581).
