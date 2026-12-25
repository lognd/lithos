### R25001 narrowing_without_mode
Status: current

Rule: the error argument of `std.control.pid` holds any difference of two `Q` values and no more (lithos 4.12, G.1, D23, N14-L446, N14-L464). With `Q = A<fixed<i16, frac: 11>>` the word is 17 bits, `-65535..=65535`. Ruling D23.

Refusing source (`refuse/src/main.qz`, line 15): the call `std.control.pid(2 * (rf.id - i.d), cfg_d, &st_d, pwm.sat)` has the interval `-131070..=131070` (18 bits).

Expected: `R25001 narrowing_without_mode` at `src/main.qz:15:30`, the first character of the error argument, naming the interval and the word.

Accepted source (`accept/src/main.qz`): the G.1 line `std.control.pid(rf.id - i.d, cfg_d, &st_d, pwm.sat)`.

The case runs on the board of `examples/bldc_esc`, as the `fn` body cases do: its fragment follows the preamble of `firmware/esc.qz` beside the shipped prelude.
