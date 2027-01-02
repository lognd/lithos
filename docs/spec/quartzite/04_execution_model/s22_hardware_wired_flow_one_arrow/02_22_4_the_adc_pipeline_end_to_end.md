# 22.4-22.5 The ADC pipeline and its cards

Status: current

Since 1.0: [9a. Readings: converters and sensors](../../1.0/09a_readings.md) goes before this text.

## 22.4 The ADC pipeline, end to end

With the chain above and

```quartzite
task dsp(buf: ring<vec<Counts<adc1>, 4>, 64>, out: shared vec<mV<q15>, 4>) {    // released once per pack_half (20.1)
    let h = buf.take_half() catch { buf.reset(); return; };
    out.write(pack.map(h.mean()));
}
```

the compiler writes: `TIM3` period, `TRGO` mux, the scan sequence with per-channel sampling times (12.2), DMA request enable, the stream with half/full interrupts, half-boundary alignment on a 4-element frame, `Overrun` detection, and the proof that the mean of 32 `int<2..=4093>` is exact in 17 bits.

When the ADC's trigger is a PWM timer event (a sense chain bound to cuprite, whose CANON K2 sample window the K6a commit owner proves), the ADC is claimed with `adc.claim(trigger: tim1.update, offset:, min_sample_time:)` (the PWM and ADC claims, s05) and that claim is the route: the compiler writes the same trigger mux and sampling time from it, `min_sample_time` must be one of the part facet's `t_sample_options` (`Q43018 sample_time_too_long`), and a second arrow to the same ADC start is a second consumer of the source (`Q33301 source_bound_twice`).

## 22.5 Cards

**B22.1 -- the conversion started twice.** linux@cc06e67d8f (2019-12-02) and zephyr@2e073cf07 (2026-09-10) show ADC overrun, not data read before the next conversion *(verified)*; no mined commit shows a double SWSTART, so the double-start mechanism is a datasheet-note card.

C: `ADC1->CR2 |= ADC_CR2_EXTEN_0; ... void TIM2_IRQHandler(void) { ADC1->CR2 |= ADC_CR2_SWSTART; }`
Quartzite, naive: a route plus `fn on_tim2(adc: Adc) inside interrupt { adc.convert(); }` -- `Q31101 periph_start_owned_by_route: ADC1.start is driven by a route from TIM2.update (stage 3)`.
Quartzite, correct: delete the handler.
Why: the trigger source is a resource with one owner; the second starter cannot exist.

**B22.2 -- the event channel with two generators.** *(no mined evidence; keywords: EVSYS, CHANNEL, generator, overwritten.)*

C: `EVSYS.CHANNEL0 = EVSYS_CHANNEL0_TCA0_OVF_LUNF_gc; ... EVSYS.CHANNEL0 = EVSYS_CHANNEL0_PORTA_PIN2_gc;`
Quartzite: two arrows; channels allocated; a manual `evsys.channel[0].write(..)` is `Q31103 event_mux_owned_by_allocation: owned by route allocation`.
Why: the register is not the interface; the arrow is.

**B22.3 -- the route that stopped in sleep.** embassy@d822bba1 (2026-07-17: LPTIM wake from STOP needed autonomous mode and its bus clock enabled in stop), zephyr@987ce41b1 (2026-10-01) *(verified)*.

C: `set_sleep_mode(SLEEP_MODE_STANDBY); sleep_cpu();   // TCB0 does not run in standby; samples stop`
Quartzite, naive: `board.tcb0.ovf -> board.adc0.start;` and `sleep_until(adc_ready, mode: standby)` -- `Q33401 route_stops_in_sleep_mode: route TCB0.ovf -> ADC0.start does not run in standby (TCB0 stops; set RUNSTDBY or use RTC.PIT)`.
Quartzite, correct: `board.rtc.pit(1kHz) -> board.adc0.start in sleep(standby);`
Why: the sleep table is a profile fact; the user names the mode and the arrow.

**B22.4 -- four spellings for one sentence.** *(no mined commit; rule from 22.2.)* Separate `wire`/`stream`/`vector`/`signal` keywords.

Naive (four keywords):
```quartzite
wire board.tim2.update(1kHz) -> board.adc1.start;   //~ R10204 keyword_foreign
```

```text
stream board.adc1.data -> buf: ring<u16, 64> on dma { half => signal(h) }
vector board.usart1.rxne = on_rx(rx, q) budget 2us priority 4;
```
Quartzite: the same three lines with `=` replaced by `->`, `=>` replaced by `->`, the keywords gone and the priority number gone (22.2). The kind is inferred from the operands and printed in the report.
Why: the reader learns one operator whose meaning is fixed by its operands, the way `+` is; the compiler still refuses a mismatch; nothing is hidden because the report prints the lowered form.

**B22.5 -- the edge interrupt on a level line.** hubris@aa843e7 (2026-02-20: STM32 EXTI is edge-only and the FPGA IRQ is the OR of several IFR bits, so a bit set after the IFR read while the line stayed asserted "is completely missed", observed during real voltage sags), zephyr@002424d7a (2026-10-05: pf1550 INTB stays asserted for an event raised after the read "without generating a new edge, so the event would never be handled"; the fix re-checks the level) *(verified)*. Class N3.

C:
```c
void EXTI9_5_IRQHandler(void) { uint8_t f = read_ifr(); ack(f); handle(f); }   // a new flag while INTB stays low: no new edge
```
Quartzite, naive: `board.pmic_int.falling -> on_pmic(..) budget 20us;` -- `Q03307 arrow_edge_on_level_source: pmic_int is driven by pf1550.intb (level, active_low, or_of(flags)); an edge user misses events raised while it is asserted; write board.pmic_int.level(.asserted) (stage 0)`.

Quartzite, correct: `board.pmic_int.level(.asserted) -> run pmic_task(pmic, ..) budget 300us;` -- the line is masked and the task released; `pmic_task` reads and clears INTB's flags over I2C; the generated tail unmasks the line, re-reads it a minimum wait of the declared spacing (13.1) after the previous release, and releases the task again while it is asserted; `policy.input.level_retries` consecutive releases that clear no flag are `.level_stuck` to the task's `on .fault`, not a storm, and a source at its declared rate never trips it (counting re-checks that found the line asserted would trip on a healthy source at its rate, which does that every time). The generated clear writes back only the bits the release read, error-ended releases go to `on .error` and do not count, a condition bit is masked at the part rather than "cleared", and `on .fault -> mask_source` drops a stuck line without resetting the board. A release that cleared nothing is confirmed by masking the condition members and sampling the line, a masking counts only when it took effect, masked conditions come back through `remask`, and the acknowledgement is written at the read. The acknowledgement is read back and a failed one carries its members to the next release, a re-masking after a `remask` step neither counts nor resets, the confirm's own bus errors are defined, and a wired-OR net is read at every driver. (A handler form, `board.pmic_int.level(.asserted) -> on_pmic(..) budget 20us`, gives the job to a handler that cannot do a bus read, `Q34001 effect_waits_in_interrupt`, so the line would stay asserted and the re-pending epilogue re-enter forever; it is `Q33304 level_source_bus_cleared_handler` naming the task form.)

C, correct: both cited fixes clear from thread context: zephyr@002424d7a "submit the work again if it is still asserted", hubris@aa843e7 runs the sequencer IRQ in a task.

Why: the bug needs three facts no single C file holds, the part's output kind, the MCU input's edge-only nature and how the part's flags are cleared; the netlist and the profiles join them and the lowering writes the mask, the re-check and the re-release.

---

