# 6.2 Cards

Status: current

**B6.1 -- clearing one interrupt flag clears them all.** [A] RIOT@578bd319 (2020-05-18: `EXTI->PR |=` "will mistakenly clear all pending interrupts instead of just ours"), zephyr@03fa5a117 (2026-08-07), zephyr@c3beabd3c (2021-02-04); the inverse slip (writing 0 to a w1c field has no effect) zephyr@66e197805, zephyr@e555f2046; the rc_w0 form (read, then clear all) RIOT@dea25437. [I-40]

C:
```c
TIFR0 |= (1 << TOV0);         // reads all pending flags as 1, ORs, writes back: clears every pending flag
```
Quartzite, naive: `tifr0.modify(|r| r | .tov0);` -- `Q51006 reg_modify_on_flag_field: modify on w1c field TIFR0.TOV0: read-modify-write clears other pending flags; use .clear(.tov0) (stage 5)`.

Quartzite, correct: `tifr0.clear(.tov0);` -- a single store, no read.

C, correct: `TIFR0 = (1 << TOV0);`

Why: the C fix is shorter than the bug and looks *wrong* to a reader who does not know the kind; it gets "fixed" back in review. The kind is in the profile and `.clear` is the only spelling. Identical instruction.

**B6.2 -- an integer where a set was meant.** [A] zephyr@4303a3d7 (enum breakage) and dozens of `set_bits(0x05)`-style APIs. [I-44]

C:
```c
UCSR0C = 0x06;                 // 8N1, if you remember the bit layout
```
Quartzite, naive: `ucsr0c.write(0x06);` -- `Q51301 reg_write_raw_int_to_layout: UCSR0C has layout Ucsr0c, not u8; write .write(ucsz: .bits8, upm: .none, usbs: .one) (stage 5)`.

Quartzite, correct: `ucsr0c.write(..reset, ucsz: .bits8);`

C, correct: `UCSR0C = (1 << UCSZ01) | (1 << UCSZ00);`

Why: the corrected C encodes a 3-bit field as two bit names plus a third in another register (`UCSZ02` in `UCSR0B`), which is exactly the multi-register `group` of section 17. The Quartzite spelling is the datasheet's table, typed.

**B6.3 -- else-if over flags that are set together.** [A] embassy@1b36829e (2026-03-17: HTIF and TCIF both set; the else-if chain handled only HTIF and the ring under-reported data until the next IRQ), zephyr@3c80b15ae (2025-10-03: imx_mu "did an if/else check, so if both ... were pending ... only one would be handled"; "could even lead to starvation"). Class N4.

C:
```c
uint32_t isr = DMA1->ISR;
if (isr & DMA_ISR_HTIF1) half(); else if (isr & DMA_ISR_TCIF1) full();   // both set: full() missed
```
Quartzite, naive, and the refusal of each spelling:
- `let f = dma.status(); if .ht in f { half(); } else if .tc in f { full(); }` -- `Q25901 dispatch_else_if_chain: else-if tests .tc of snapshot f after .ht; DMA1 channel 1 flags are not exclusive; handle each: for x in f { match x { .. } } (stage 2)`.
- `match f { .ht => half(), .tc => full(), _ => {} }` -- `Q25902 dispatch_single_member_match: single-member patterns on snapshot f; a set is not an enum; write for x in f { match x { .. } } (stage 2)`: a single-member pattern on a set is the same first-arm-wins chain.
- `match f { {.ht, ..} => half(), {.tc, ..} => full(), _ => {} }` -- `Q45909 dispatch_open_set_pattern: set pattern {.ht, ..} on non-exclusive snapshot f; write an exact pattern for every subset, or for x in f { match x { .. } } (stage 4)`.
- `if .ht in f { half(); return; } if .tc in f { full(); }` -- `Q45902 dispatch_exit_skips_test: after .ht in f, 'return' skips the test of .tc (stage 4)`, the shape embassy@1b36829e's message describes ("only cleared HTIF and returned").
- the repair the `Q25902 dispatch_single_member_match` message might seem to invite, `match f { {.ht} => half(), {.tc} => full(), _ => {} }` -- `Q45901 dispatch_subset_to_wildcard: match over snapshot f sends {.ht, .tc} to '_', which runs neither half() nor full(); handle each member: for x in f { match x { .ht => half(), .tc => full() } } (stage 4)`.
- `if .ht in f { half(); }` with TCIE enabled -- `Q45903 dispatch_member_untested: dispatch member .tc of f (TCIE is enabled) is not tested on any path; test it, or write if .tc in f { } to drop it (stage 4)`, where the generated clear would otherwise clear TC at the read and lose the completion.
- the usual C shape `if .ht in dma.status() { half(); } else if .tc in dma.status() { full(); }` -- `Q45904 dispatch_second_read: second read of DMA1 channel 1 status in one dispatch; bind it once (stage 4)`.
- the iteration form with an early exit, `for x in dma.status() { match x { .ht => { half(); return; }, .tc => full() } }` -- `Q45906 dispatch_loop_exit_undispatched: 'return' in the arm for .ht leaves .tc of the snapshot undispatched (order [ht, tc]) (stage 4)`, embassy@1b36829e's "only cleared HTIF and returned" once more; `continue` in place of `return` is legal.

Quartzite, correct:
```quartzite
for x in dma.status() { match x { .ht => half(), .tc => full(), .te => panic(.dma_transfer) } }   // order [ht, tc, te]
```
or the stream arrow's completion block `{ half -> e1; full -> e2; error -> h; }` (22.2), which never shows the register. `dma.status()` is the channel handle's read of `DMA1.ISR`, masked to the channel's own fields. The iteration order is the profile's `order`, not bit order: on the STM32 DMA the channel's transfer-complete flag sits below its half-transfer flag ([A] STMicroelectronics/cmsis_device_l4@ca0bfa2b `Include/stm32l476xx.h`: `DMA_ISR_TCIF1_Pos` = 1, `DMA_ISR_HTIF1_Pos` = 2), so a bit-order loop would run `full()` before `half()` when both are pending, which is the delayed-handler case embassy@1b36829e describes.

C, correct: two independent `if`s, in the right order.

Why: a flag snapshot is a set, not an enum; the chain that is right for an enum is wrong for a set, and the type knows which it has. Every accepted form is exhaustive against the enabled mask, the loop's `match`, one test per member on every path (6.1 check 1) and an exhaustive set-pattern `match`, so enabling a new flag breaks the build instead of being ignored, a drop is a written empty branch or a guard the report lists (and a set-pattern match prints its dispatch table), no exit leaves a later member behind, and the order the halves are consumed in is a declared fact. The generated clear removes only the members this snapshot observed, right after the read, so a TC, or a second HT, that sets while `half()` runs is dispatched on re-entry (20.2, B20.10).

---
