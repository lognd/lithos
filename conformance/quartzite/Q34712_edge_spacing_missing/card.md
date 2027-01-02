### Q34712 edge_spacing_missing -- the interrupt storm that starved the monitor
Evidence: [A] ArduPilot@17800322 (2026-10-03: a 4 MHz clock on a soft-serial EXTI line starved the RTOS timer, so the monitor thread never ran), [A] Betaflight@e5071ce4e (a latched NVIC IRQ re-entered without bound).

C bug:
```c
void EXTI9_5_IRQHandler(void) { softserial_edge(); }   // a noisy line runs this back to back; threads never run
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz;
fn on_edge() inside interrupt { }
rx_edge -> on_edge() budget 2us;
```
Expected: `Q34712 edge_spacing_missing`, layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision), at `src/main.qz:1:1`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
source rx_edge: event(board.exti5) rate ..=9.6kHz on .storm -> mask_for(1ms);
fn on_edge() inside interrupt { }
rx_edge -> on_edge() budget 2us;
```
Correct C:
```c
void EXTI9_5_IRQHandler(void) {
    uint32_t m = __get_BASEPRI(); __set_BASEPRI(TICK_PRI);   /* now(), 13.1: this core has no 64-bit load, so the tick is held off for the two loads */
    uint64_t s = tick_count << 16; __set_BASEPRI(m);         /* the stamp: the 64-bit tick count, as 48.16 */
    if (s + TOL < next_ok) {                                 /* ahead of the declared rate */
        EXTI->IMR1 &= ~EXTI_IMR1_IM5; arm_unmask(1); return; /* refuse: mask the line; 1 ms later the tick clears its pending bit, then unmasks it */
    }
    next_ok = (s > next_ok ? s : next_ok) + GAP;             /* next_ok: static uint64_t, 8 B (27.4a) */
    softserial_edge();
}
/* GAP = g_min / q.hi and TOL = (j + q.hi) / q.hi, in ticks x 65536, GAP rounded down and TOL up (21.3);
   no legal edge is refused and at most A(t) bodies run. arm_unmask(1) has the tick run, 1 ms later,
   EXTI->PR1 = EXTI_PR1_PIF5; EXTI->IMR1 |= EXTI_IMR1_IM5; in that order: an edge latched under the mask
   is dropped, never stamped late (21.3) */
```
Why better: arrival ahead of the declared rate is a fault class with a required handler; the check runs in the line's own entry and masks the line at the first arrival it refuses, so no level can starve it, and every row below is charged a bound the entry enforces.

Test:
```toml
schema = 1
code = "Q34712"
slug = "edge_spacing_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["rx_edge", "storm"]
witness = {}
[accept]
allow = []
```
