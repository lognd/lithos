Q25513 duty_out_of_range
proven Duty3 on a plain Pwm3 is accepted
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L582); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: a `Duty3` of three fields each inside `0..=1` on a plain `Pwm3`; the clamp is still emitted. The ticket first measures the fields `svm` and the quad_fc motor mix produce; if they are refused it edits the example to end in `.sat` and reports it (N14-L582).
