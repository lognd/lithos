# 2a. One line of each form

Status: draft | not checked. Only its writer has tested this page. If a program shows that it is wrong, open a ticket with the label design and put the program into it.

Each line is accepted as it stands and shows one form, with the page that says what it means. The names in it are examples. A board file has its forms in the book of the board language, a fact file on page 16.

## 2a.1 Items

| One line | Page |
|---|---|
| `use std.control.{pid, lowpass};` | 1.4 |
| `use cuprite:nucleo_g474re@c.board_netlist as board;` | 1.1 |
| `policy { ..std.policy, waivers: 1 }` | 18.8 |
| `runtime { ..board.runtime, idle: wfi }` | 10.6 |
| `budget { flash: 28KiB, ram: 2KiB, stack: 1KiB }` | 18.9 |
| `fuses { clock: crystal, bod: 2.7V }` | 15.2 |
| `let tim2 = board.tim2.claim(at: 20kHz);` | 9.2 |
| `const steps: [4]pct<u16> = [0%, 5%, 25%, 100%];` | 5.4 |
| `layout Sample { at: Instant, height: m<i16>, phase: Phase }` | 5.3 |
| `enum Mode: u2 { off, armed, failsafe }` | 5.2 |
| `error StoreError = Crc \| Version;` | 6.5 |
| `unit turn = 360deg;` | 4 |
| `fn upto<T>(x: T, hi: T) -> T { if x > hi { return hi; } return x; }` | 6.2 |
| `fn get(k: u8) -> u8!Timeout waits;` | 6.2 |
| `fn on_btn(n: shared u16) inside interrupt { n.set(0); }` | 10.2 |
| `task blink(led: Output) { static on: bool = false; on = not on; led.set(on); }` | 10 |
| `shared goal: degC<fixed<i16, frac: 4>> = 20degC;` | 11.1 |
| `shared want: Speed age ..=200ms;` | 13 |
| `shared q: queue<u8, 16>;` | 11.5 |
| `event pressed;` | 11.6 |
| `run blink(board.led) every 500ms budget 20us;` | 10.3 |
| `run read(batt) every 1s deadline 1s budget 1ms on .error -> count(errs, consecutive: 5, then: panic);` | 14.3 |
| `run console(tx, rx) background;` | 10.7 |
| `board.btn.falling -> pressed;` | 11.6 |
| `board.btn.falling -> on_btn(presses) every >= 5ms budget 2us;` | 10.2 |
| `adc.data -> samples: ring<u16, 64>;` | 7b.1 |
| `watchdog board.iwdg every 250ms startup 1.5s { watch blink; watch console within 10s; }` | 13 |
| `mode ground { stops [control]; idle: sleep(stop1); on .launch -> flight; }` | 10b |
| `require fits: samples < 100;` | 18a |
| `extern "C" lib "fir.o" { fn fir_q15(x: &[]i16) -> i16 budget 20us stack 64B assumed("64 samples took 9us", expires: 2027-12); }` | 19 |
| `probe falls: board.led.fell();` | 17.1 |
| `test blinks { duration 5s; drive board.vbat: step(0V -> 3.7V, at: 2ms); expect period: count(falls) in 4..=5; }` | 17.2 |
| `test bringup power { step supply measure "3V3 at C5" in 3.2V..=3.4V; }` | 17.6 |

## 2a.2 Statements

| One line | Page |
|---|---|
| `let t = now();` | 6.3 |
| `let (ch, buf, _) = t.cancel();` | 7.9 |
| `var sum: u32 = 0;` | 6.3 |
| `static down: bool debounce(20ms) = false;` | 4b |
| `static st: PidState<Duty> = .zero on [mode.drive.entry] -> init;` | 21.2 |
| `retained boots: u16 = 0;` | 15.6 |
| `a.b[2] += 1;` | 3 |
| `_ = q.push(x);` | 6.5 |
| `if on { f(); } else if up { g(); } else { h(); }` | 6.3 |
| `match rx.read() { ok(b) => put(b), none => { }, error.Lost => return, error(e) => { lost += 1; } }` | 6.5 |
| `for i in 0..8 { sum += t[i]; }` | 6.4 |
| `while not ready.get() bound 100 { step(); } orelse { return error.Timeout; }` | 6.4 |
| `return x;` | 6.2 |
| `defer led.set(false);` | 14.5 |
| `lock (a, b) { a = b; }` | 11.4 |
| `within 30ms { await go; } catch { f(); }` | 11.7 |
| `fan.duty(50%) commit at tim2.update;` | 9.4 |

## 2a.3 Values

| One line | Page |
|---|---|
| `x.to(u8, .sat)` | 3.5 |
| `q.pop() orelse 0` | 6.5 |
| `try load(k)` | 6.5 |
| `await e within 5ms catch return` | 11.7 |
| `raw \|> scale($, 3) \|> clamp($, 0, 99)` | 6.6 |
| `if on { 1 } else { 0 }` | 6.3 |
| `match m { .off => 0, .armed \| .failsafe => 1 }` | 6.3 |
| `(flags & 0x0F) == 3` | 3 |
| `x in 3..=9` | 6.3 |
| `&t[2..n]` | 5.5 |
| `x[7:4]` | 5.5 |
| `"{v:.2} at {t:ms}\n"` | 4a |

## 2a.4 Types

| One line | Page |
|---|---|
| `&mut Flash[Locked -> Unlocked, on error \| cancelled -> Locked]` | 7.3 |
| `&[]u8` | 5.5 |
| `?u16!FrameError` | 6.5 |
| `V<fixed<i16, frac: 11>>` | 3 |
| `int<0..=99>` | 3 |
| `mV<u16> +/- auto` | 4a |
| `[16]Sample` | 5.4 |

## 2a.5 What this rests on

Every line above is an accepted line of `ref/grammar_cases.txt`.
