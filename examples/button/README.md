# button

A push button read with debounce, held as text. The second program of the quartzite first programs. This
workspace is NOT built: `qz` stops at the first word it does not read.

```
lithos.toml                     the only workspace manifest
board/first_btn.cup             the board: a switch part btn1 and the open-drain net btn on u2.pb4 (pull-up, active low)
button/gaps/button.qz.gap       the firmware as text, with the refusals recorded in its header
pkgs/                           vendored packages, unchanged from blinky
```

## Run it

```
../../target/debug/cup check
../../target/debug/qz check
```

`cup check` accepts the board (exit 0). `qz check` ends `qz: not built: a workspace with no quartzite member` (exit 3),
because the program is a `.gap` file that `qz` does not read.

## Why it is a gap

Saved as `button/button.qz`, the program is refused three times, each time at the first word that is not built (an
uncoded `not built` line, exit 3):

1. the policy key `input.bounce: ..=10ms` (`..=` is not read);
2. the parameter type `Input`;
3. the net type `open_drain` of the net `btn`.

`btn.pressed()` and `debounce(20ms)` are not reached. The header of the `.gap` file has the lines verbatim.
