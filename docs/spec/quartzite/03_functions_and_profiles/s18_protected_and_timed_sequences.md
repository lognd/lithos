# 18. Protected and timed sequences

Status: current

Since 1.0: [16. Fact files](../1.0/16_fact_files.md) goes before this text.

Declared in architecture, IP-block or part fact files, never in a program:

```qzp
sequence ccp_write(reg, val) window 4cycles no_other_store needs_interrupts_masked {
    steps { CCP = 0xD8; reg = val; }
    lower avr asm "out CCP, r_sig; sts reg, r_val";
}
sequence i2c_recover(bus) { steps { for _ in 0..9 { scl.pulse(); if sda.level() == .hi { break; } } stop(); } }
sequence adc_calibrate(adc) requires(adc.disabled) settle(2, clock: adc_clock) { steps { adc.ADCAL = 1; await adc.ADCAL == 0 within 10us; } }
```

- Variants: `needs_interrupts_masked`, `ordered`, `exclusive(P)`, `requires(..)`, `settle(n, clock: c)`. Template parameters must be declared. Every `await` inside a sequence has a `within`: there is no unbounded hardware wait (`Q04201 sequence_await_unbounded`). [I-30]
- A sequence with a `window` or `no_other_store` clause must carry a `lower <arch> asm "..";` bundle, an instruction list in the `mc` table's mnemonics that the backend emits unchanged (29.5.4 MC4; no other assembler's syntax); stage 9 verifies the bundle's presence and shape, never a reconstruction from compiled code. A windowed sequence without one is `Q07108 fact_sequence_bundle_missing`.
- (class N2) In a bundle a bit operand is written `bit(R.F)` or `mask(R.F)` and resolved from the profile; a literal bit operand of a bit instruction (`sbrc sbrs sbi cbi bst bld` on AVR; `tst`/`bfi`/`ubfx` immediates elsewhere) that disagrees with the field it addresses is `Q92002 bundle_bit_operand_mismatch` at stage 9 (B18.3).
- A field marked `protected(by: s)` cannot be written by a plain store (`Q52001 protected_field_plain_store`). The window is checked on the binary (`Q92001 protected_window_missed`, stage 9): the verifier measures the emitted instructions against the cycle budget, so an optimizer that reorders or a helper that spills cannot break it silently.
- `write_once` fields are typestates: `clk.lock_config()` consumes `Clk` and returns `ClkLocked`; a second write is `Q52002 write_once_second_write`.
- The same mechanism covers `via(TEMP)` accesses (17.2), ADC calibration (12.2), bus recovery (12.3), part reset pulses (12.3), vector-table relocation (`IVSEL`, 20.3), rail power-up (16.2), the preload-and-update sequence of an atomic PWM duty group (`commit { .. } at <event>` and `std.pwm3`, s05; CANON K25) and the writes and page switch of a `calibration` region (25). One idea.
- **No program-level sequence in v0** (decision Q674). A cycle-timed sequence written in a program (a bit-banged 1-Wire bus, an LED string) is `Q10001 tier_construct_not_in_tier: sequence in a program is not in tier v0; declare it in the part or architecture fact file through a .qzpatch with because:`: the waiver path is a profile patch, counted like every `.qzpatch` (16.1, `Q07002 profile_source_disagreement`), so the timing window is still verified on the binary (`Q92001 protected_window_missed`). A program has no busy wait to build one from.

**B18.1 -- the CCP window missed.** avr-libc@ebbed45 (2026-06-25: in the libc's own inline asm for AVR Dx, `out CCP; lds; sbr; sts` put a multi-cycle LDS inside the window, the protected store "silently discarded", so `wdt_enable()` never enabled the WDT) *(verified)*. The incident was in hand-written asm, which is why bundles are verified on the binary too.

C: `CCP = 0xD8; CLKPR = 0x01;   // two stores today; tomorrow the compiler hoists a load between them`
Quartzite: `board.clk.set_prescaler(.div2);` -- plain store is `Q52001 protected_field_plain_store`; a missed window is `Q92001 protected_window_missed: ccp_write at 0x1A4: 6 cycles between CCP and CLKPR stores, window 4` at stage 9.
Why: checked where it can fail, in the binary, which C cannot check at all.

**B18.2 -- `while (!(SR & RDY));`.** zephyr@01ff7ba6e (2020-06-03: stm32_lptim waited forever on ARROK when ARR had never been written) *(verified)*. [I-30] Holzmann rule 2.

C: `while (!(ADC1->ISR & ADC_ISR_EOC));`
Quartzite, naive: `loop { if adc.isr.read().eoc { break; } }` -- `Q34203 loop_without_bound: unbounded loop in a budgeted context; write poll_until(..) within d or await`.
Quartzite, correct: `poll_until(adc.isr.read().eoc, every: 1us) within 50us catch return error.AdcStuck;` -- or nothing, since `adc.read()` already has the bound from the profile.
C, correct: `uint32_t t = 1000; while (!(ADC1->ISR & ADC_ISR_EOC) && --t); if (!t) return -ETIMEDOUT;`
Why: identical in length to the fixed C; the unbounded form has no spelling, and the timeout is a number from the profile rather than a count of loop iterations whose duration nobody knows.

**B18.3 -- the mask where a bit number was meant.** avr-libc@ebbed45 (2026-06-25: `sbrc reg, WDT_SYNCBUSY_bm`; SBRC takes a bit position and `_bm` is the mask 0x01, so bit 1 was tested and the SYNCBUSY wait was a no-op), linux@4cbe530c02 (2026-09-19: `BIT(TPS65219_MFP_GPIO_STATUS_MASK)` with the mask already `BIT(4)` tested bit 16) *(verified)*. Class N2.

C:
```c
if (reg & BIT(STATUS_MASK)) ..;                                // BIT(BIT(4)) == bit 16
asm("sbrc %0, %1" :: "r"(s), "I"(WDT_SYNCBUSY_bm));           // position expected, mask given
```
Quartzite, user code: no spelling. Fields are named (`reg.status.syncbusy`), so a position and a mask never meet.

Quartzite, profile bundle: `lower avr asm "lds r_s, WDT_STATUS; sbrc r_s, 1; ..";` -- `Q92002 bundle_bit_operand_mismatch: bundle wdt_sync: sbrc bit operand 1 does not match WDT.STATUS.SYNCBUSY at bit 0; write bit(WDT.STATUS.SYNCBUSY) (stage 9)`.

Why: the user-code half of the class was already unwritable; avr-libc's instance lived in hand-written asm, which is where Quartzite places its trust (the bundle rule above), so the bundle check is where the rule has to be.

---

