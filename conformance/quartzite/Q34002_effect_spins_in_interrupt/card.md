### Q34002 effect_spins_in_interrupt
Status: current

Rule: spins in an interrupt context (15.1, 20.2). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn settle() { var n: u8 = 0; loop { n +|= 1; if n == 200 { break; } } }
fn on_edge() inside interrupt { settle(); }
rx_edge -> on_edge() budget 2us;
```
Expected: `Q34002 effect_spins_in_interrupt` at `src/main.qz:3:26`.

Fix (`accept/`): bound the callee's loop (a `for` over an interval), so `settle` has no `spins` effect (15.1).

Why this source: 15.1, 21.3 (decision N14-Q169): the effect codes are for `spins` reached through a call; `settle` holds a loop with no C6 trip bound, so it has `spins`, and `interrupt fn` forbids it. The loop is not written in the handler, so `Q34203 loop_unbounded_in_budgeted` does not apply. Source line 1 is the `Q34001 effect_waits_in_interrupt` case's.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
