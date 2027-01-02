# 8. Pins

Status: current | checked

A pin of the processor is what the board file says it is: an input or an output, which level means on, what holds it while nobody drives it, where it starts. The program names the net and says one thing only: on or off. This page says who states what, what a program can do with a pin, and what happens to every pin between the reset and the first task.

## 8.1 What you write and what you read

The board file has an LED and a key:

```cuprite
board first_btn rev a {
    net led: push_pull { u2.pa5 as gpio.out, r_led.p1, r_off.p1 } safe(off: low);
    net btn: open_drain { u2.pb5 as gpio.in pull(up) active_low, key.p1 }
    unused u2: analog;
}
```

The program toggles the LED once for each press:

```quartzite
task button(btn: Input, led: Output) {
    static pressed: bool debounce(20ms) = false;
    static on: bool = false;
    let was = pressed;
    pressed = btn.pressed();
    if pressed and not was { on = not on; led.set(on); }
}

run button(board.btn, board.led) every 5ms budget 10us;
```

The key pulls its net to ground, so *pressed* is low here. The program does not know that. On a board where the key pulls to the supply `pull(up) active_low` becomes `pull(down)`, and `pressed()` stays as it is; only an arrow (8.3) names the other edge.

A net that the program switches needs a safe level. Without `safe(off: low)`:

```text
Q07103 fact_pin_safe_missing: this program drives `led`, and the board does not say which level is safe there
  --> button.qz:9:23
9 | run button(board.btn, board.led) every 5ms budget 10us;
  |                       ^^^^^^^^^
  = fix: in first_btn.cup, behind the braces of `net led`: safe(off: low)
```

The fix names the level at which the net is off: `low` here, `high` for a pin that is `active_low`.

## 8.2 Who says what

| | The board file | The program |
|---|---|---|
| which pin | `u2.pa5`, in one net | never |
| input or output | `as gpio.in`, `as gpio.out` | the type of the parameter that gets it: `Input`, `Output` |
| which level is on | `active_low`; without it high is on | never: `true` is on |
| the pull inside the processor | `pull(up)`, `pull(down)`; without it none | never |
| the first and the safe level | `safe(off: low)`, `safe(off: high)` | never |
| pins in no net | `unused u2: analog;` | never |

- A program names nets. `run blink(board.pa5)` is `R20201 name_unresolved`, and the message names the net that has the pin. A net that is asked for something that no pin of it is on this board is `Q07101 pin_use_missing`: `run blink(board.btn)`, and `pwm(out: board.btn)` in a claim.
- **A safe level is needed where the program sets the pin or a timer drives it.** The inputs of a timer and the pins of ports, buses and converters need none. A level that the board check derives, for a gate, an enable or a select (cuprite 4.7), counts like a written one, here and in the next rule.
- `safe(off: high)` says that the net is on when it is low, so its pin says `active_low`, else the board is `Q07126 facts_contradict`. This is asked of inputs, outputs, channels of a timer and its fault line; at a port, a bus or a converter nothing is on or off.
- `active_low` with `safe(off: low)` is accepted: such a net is on where it is safe, as the reset line of a chip is. The report lists these nets, and the inputs that their own pull turns on, `pull(up)` without `active_low` or `pull(down)` with it: such a key reads pressed while nobody touches it.
- A pin has one owner. In two run lines it is `Q43005 linear_value_used_twice`; a claim beside a run line or another claim is `Q43001 claimed_twice`. An arrow has the use `gpio.in` of its pin (8.5): a task may read the key whose edge starts another one. An output that several contexts switch is `shared` and set in a `lock` (7.8).
- **A net can hang on two pins, each with a use of its own**, and what the program asks for says which one it means. With `u2.pa6 as tim1.bkin active_low` and `u2.pb3 as gpio.in active_low` on the net `nfault` the timer stops by itself, and a task reads `board.nfault`. Both say the same about `active_low`, else it is `Q07126`. The same use at both, `gpio.in` twice, is `C52202 pin_function_taken`. **A program drives one of them at most**, with `set`, a timer, a port or a bus; the other one only reads. A second one that drives is `Q43001`.
- A function such as `usart1.tx` stands at one pin of the board, else it is `C52202` too. So the claim of a port or a bus finds its pins by itself (chapter 9).
- The pull is on while the pin is read. On a pin that can only drive, `gpio.out`, `tx`, `sck`, `de` or an output of a timer that cannot read, `pull` is `C52201`; so it is on a pin of a G474 that is only analog. One that the processor does not have is `Q03501 pin_role_unavailable`: `pull(down)` on an ATmega.

## 8.3 What a program can do with a pin

| Operation | Header | What it does |
|---|---|---|
| `led.set(on)` | `fn set(p: &mut Output, on: bool)` | turns the net on or off; it stays so until the next `set` |
| `btn.pressed()` | `fn pressed(p: &Input) -> bool` | `true` when the net is on at this moment |
| `nfault.asserted()` | `fn asserted(p: &Input) -> bool` | the same, for nets that are no keys |

- None of them waits and none can fail. They may stand in every body: a task, a handler, a lock, a function that gets the pin as a parameter (chapter 7).
- `set` moves this pin and no other, also when a handler sets a pin of the same port at the same moment.
- `led.set(1)` is `R25218 bare_int_to_port`; `led.set(true)` is accepted.
- An operation that the pin does not have is `R20204 member_unknown`: an input has no `set`, an output no `pressed`. An output cannot be read back: keep what you set in a `static`, as `on` above. Whole ports, outputs that only pull low, `toggle`, and a pin that changes its direction are not in 1.0.
- `board.btn.falling` and `board.btn.rising` start a handler or a task (chapter 10). They speak of the voltage on the pin, whatever *on* means. Two pins that share an edge line of the chip, on a G474 those with one number on two ports, are `Q03302 exti_line_shared`. On an ATmega328P only pd2 and pd3 have one; another pin is `Q03501`. A line that another chip holds at a level until somebody serves it has no edge that counts, `Q03307 arrow_edge_on_level_source`: read it in a task that runs `every`.

## 8.4 From the reset to the first task

1. Behind a reset no pin of a net drives. The pull on the board holds each net that has a safe level; `lithos check` proves it. A boot loader can leave its pins in any state.
2. **First every pin stops driving**, for a loader can have left two pins of one net at work.
3. **An output gets its level and drives after that.** The level is the safe one, so the net does not move. An input gets its pull, and is read after the time that the part file gives for a pull to move a bare pin.
4. The pins of blocks, and those of nets that this program does not use, are put back to where a reset leaves them. A block takes its pins when it is set up (15.2).
5. A pin in no net gets the mode of the line `unused u2: ..;`.
6. **The debug port keeps its pins**, those that `boot u2 { debug: swd }` names, whatever `unused` says. On a G474 they are pa13 and pa14; another use of one is `C52202`. On an ATmega the line names the reset pin and no more: the pins by which a programmer writes the chip are free for nets, such as pb5 with the LED of an Uno.

- The start writes the registers of each port as a whole, so nothing that a loader has left lasts.
- A reset line that is `active_low` with `safe(off: low)` starts with its chip held in reset, until the program says `set(false)`.
- `unused` has four modes: `analog` (the pin is not read at all: the least current), `pull_up`, `pull_down`, `drive_low`. A mode that the processor lacks is `Q03501` at the word. A board with free pins and without the line is `Q07104 fact_unused_pin_policy_missing`.
- A pin that the chip reads at the reset to choose what it starts, pb8 of a G474 or pe2 of an ATmega32U4, is a common pin afterwards. Until then the board has to hold its level.
- In a panic every output goes back to its safe level (14.6).

| | STM32G474 | RP2040 | ATmega328P, 32U4 |
|---|---|---|---|
| behind the reset | analog; pa13, pa15 and pb4 are pulled up, pa14 down | read, weak pull to ground | read, no pull; pf4 to pf7 of a 32U4 belong to its debug port while its fuse is set |
| `pull` | up, down | up, down | up |
| `unused` | all four | all four | `pull_up`, `drive_low` |

## 8.5 One pin, two uses

A board that one can buy serves many programs. Its file may give a pin several uses:

```cuprite
board nucleo rev c {
    net led: push_pull { u2.pa5 as gpio.out or tim2.ch1, r_led.p1, r_off.p1 } safe(off: low);
    unused u2: analog;
}
```

- The program uses one of them, for the whole program. `run blink(board.led)` takes the output, `tim2.ch(1).pwm(out: board.led)` the timer. A program with both lines is `Q43001 claimed_twice`; with either one it is accepted.
- An arrow counts as the use `gpio.in`. Beside another use of the same pin it is `Q43001`: with `as gpio.in or gpio.out` the own `set` of the program would start `board.x.rising -> ..`.
- `active_low` and `safe` hold for each use, `pull` for those that read. The board is checked with each.

## 8.6 What this rests on

- `ref/pins.py` gives the stores of the start for a board and a program, the level of each `set`, the answer of `pressed`, the nets that the report names as on, and what is refused. `ref/pins.txt` has 560 boards.
- A machine of pins, pulls and nets that knows no order of the steps (`ref/pins_attack.c`) carried them out for 228,084 random boards on three processors (seeds 1 to 6, 50,000 programs each), 144,010 of them with two pins on a net. Each began with pins that a loader had left in any state, driving too. No output left its safe level before its first `set`, and one that the loader had left at the other level went over once and stayed; no other pin drove a level that it had not driven before, and no two pins of a net drove against each other that had not done so before; at the end each was what 8.4 says; no `set` moved another pin. For the other 71,916, which are refused, a second reading of the rules named the same first reason. Each of 74 wrong versions was found.
- Why the order is enough: a pin shows a level only when the level is in the latch and the pin may drive. The start gives both in this order, so the first level that shows is the right one, and until then the pull of the net holds. `set` is one store that names one pin: there is no moment at which it could write back an old value of another.
- To check in the documents: the states behind a reset (RM0440 9.3, DS12288 table of the pins; the data sheet of the RP2040, 2.19; DS40002061 and the manual of the 32U4); that analog mode takes the pull off on a G474.
- Taken for granted: the pull that the board file states is there and beats the one inside the chip, or both of them when the net hangs on two pins (the board check counts them); only the program writes the ports; a reset of an RP2040 resets its pads too; the numbers of the part file are right.

Not claimed: how steep an edge is; that an input with a capacitor on its net has reached its level when the first task reads it (a stored value with `debounce` takes care of that); what a boot loader does with the pins before the program starts; a net that two chips drive against each other, which is a matter of the board check; that somebody has looked at the refusals of 8.3 with a second program.
