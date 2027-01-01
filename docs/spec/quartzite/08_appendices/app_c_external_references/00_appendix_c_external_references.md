# Appendix C. External references

Status: current

Up: [08 Appendices](../README.md). Prev: [Appendix B](../app_b_cards_without_mined_or_incident_evidence.md). Next: [Semantics and kernel references](01_semantics_and_kernel.md).

Sources by topic, each group or item graded:

- **[B]** a primary document (standard, reference manual, vendor header or errata notice, airworthiness directive) read at the locator given;
- **[C]** a source read at the page or abstract (not in full text); the vetting line is the group heading's;
- **[R]** cited from memory: reading context only. No rule, check or number of this specification rests on an [R] item. Every fact that an example or a card leans on is listed in [Appendix E](../app_e_assumptions_and_their_disposition.md) with its disposition (verified, accepted assumption with its owner, or scope-cut).

Mined commits (`[A] repo@commit`) are cited where they are used (cards, Appendix D); Appendix E.5 states how they were checked.

## Grammar and syntax [C]

Read at the page; used for the rationale of the syntax decisions (Appendix F.1), never as a normative source.

- Rust Reference, struct expressions (`NO_STRUCT_LITERAL`); tokens (`.` after an integer literal); attributes (ECMA-334/335 lineage). rustc `expect_gt` (`>>` splitting); `tests/ui/parser/bastion-of-the-turbofish.rs`; RFC PR 2527 (undisambiguated generics, closed); RFC 558 (chained comparisons); RFC 463 (future-proof literal suffixes); issue #2569 (`#![attr]`).
- Go spec: composite literals in headers, semicolons, IncDec statements; Go FAQ; issue 20777 (Griesemer).
- Zig: langref (operators, builtins), `lib/std/zig/Parse.zig` (chained comparison, `&&`, mismatched whitespace diagnostics), PR #30160 (undefined precedence); Zig Zen; matklad, "Zig's lovely syntax" (2025).
- Swift Evolution SE-0056 (trailing closures in `guard`, rejected), SE-0077 (precedence groups); TSPL lexical structure (operator whitespace); Swift forums on attributes and literal suffixes (Lattner, Rose, Groff).
- C++: N1757 (right angle brackets), N2761 (attributes), N2378/N2765 (UDLs), N2747 (Crowl's UDL concerns), N3642 (chrono literals), P2552 (ignorable attributes).
- Python PEP 318, PEP 465, PEP 572, PEP 3101; Ada 2022 RM 4.4; Lua 5.4 manual 3.4.5; SEI CERT DCL37-C (reserved identifiers).
- PHP RFC "shorter attribute syntax"; Kotlin blog (annotation syntax, modifiers vs annotations); D forum (Bright on UDA syntax; Davis on the keyword/`@` split); Nim manual (pragmas); JSR 175 public draft; Ada 2012 rationale (aspects).
- Clojure reader reference and "weird characters" guide; Stuart Sierra on `#()`; Scala 2.13 spec 6 (placeholder syntax), Odersky on `_` (contributors forum), Scala 3 wildcards; Kotlin coding conventions (`it`); Swift closures (`$0`); Elixir `Kernel.|>/2` and the 1.12 release post (`then/2`); OCaml Stdlib `|>`; TC39 pipeline operator proposal, wiki and issue #91; Elm guide and discourse (nested record update); OCaml manual (record `with`); Haskell 2010 3.15.3; GHC proposals 0282, 0366; `OverloadedRecordUpdate` docs; Rust Book ch. 5 (`..base`).
- F# units of measure docs; Kennedy's slides (2008); fsharpforfunandprofit on units; Frink FAQ; Unitful docs (units, new units, temperature); Verilog time literals (sv-bc 1949); SPICE scale factors (EasyEDA manual); KiCad forum on `mu` (micro sign); RKM code (IEC 60062); Boost.Units temperature example; Pint non-multiplicative units; Wolfram `Quantity`; Fortress specification 0707; CSS Syntax Level 3; GNU units temperature conversions; Rust internals pre-RFC custom suffixes.

## Firmware incidents, standards and expert writing

Checked against the source named:

- [B] FAA AD 2015-09-07, Amendment 39-18153, Docket FAA-2015-0936, 80 FR 24789 (2015-05-01), effective 2015-05-01: Boeing 787 generator control units, "a software counter internal to the GCUs that will overflow after 248 days of continuous power" (Appendix E.3 for what the directive does not state).
- [B] EASA AD 2017-0129, issued 2017-07-25, effective 2017-08-01, A350-941: power cycle at intervals not exceeding 149 hours.
- [B] Mars Climate Orbiter Mishap Investigation Board Phase I report (1999-11-10), `https://llis.nasa.gov/llis_lib/pdf/1009464main1_0641-mr.pdf` (cited by this report, not as "NASA LLIS 641").
- [B] CVE-2018-16526 (FreeRTOS+TCP up to V10.0.1). [C] LWN 342330, "Fun with NULL pointers, part 1" (Corbet, 2009-07-20); the article does not name CVE-2009-1897, so both are cited.
- [C] Barr's Toyota ETCS material on safetyresearch.net and Koopman's Toyota slides (2014-09-18) exist as cited; Koopman's code facts cite Barr's testimony.
- [C] Ganssle, "A Guide to Debouncing": the 6 ms figure excludes two outliers, one at 157 ms (B10.2). [C] Duffy, "The error model" (2016-02-07). [C] Biffle, "Crash recovery in 256 bytes" (2024-12-14).
- [B] STMicroelectronics STM32F4xx Standard Peripheral Library documentation, USART interrupt and flag functions: ORE and IDLE "are cleared by software sequence" (a read of USART_SR followed by a read of USART_DR); `USART_IT_ORE_RX` is the "OverRun Error interrupt if the RXNEIE bit is set" (17.1, 20.2, 1.2).
- [B] RM0090 (STM32F405/415, F407/417, F427/437, F429/439 reference manual), USART_CR3 bit 0 EIE: an error interrupt "is generated whenever DMAR=1 in the USART_CR3 register and FE=1 or ORE=1 or NF=1 in the USART_SR register" (17.1).
- [B] STMicroelectronics CMSIS device headers (`STMicroelectronics/cmsis_device_l4`, `_g4`, `_f7`, `_f4`, `_h7`, branch master, read 2026-11-08): `stm32l476xx.h`, `stm32g474xx.h`, `stm32f767xx.h`, `stm32h743xx.h` define `USART_ICR_ORECF` at bit 3; `stm32l476xx.h` orders `DMA_ISR` as `GIF1` bit 0, `TCIF1` bit 1, `HTIF1` bit 2, `TEIF1` bit 3 and defines `USART_ISR_RTOF` (bit 11) and `USART_CR1_RTOIE` (bit 26); `stm32l476xx.h` and `stm32f407xx.h` give USART1 one vector, `USART1_IRQn = 37` "USART1 global Interrupt".
- [B] STMicroelectronics `stm32l4xx_ll_tim.h` (`STMicroelectronics/stm32l4xx_hal_driver`, master, read 2026-11-08), `LL_TIM_SetUpdateSource`: with `URS` set "only counter overflow/underflow generates an update interrupt or DMA request if enabled"; with it clear, setting the UG bit does too (13.1).
- [B] Arm, Cortex-M7 (AT610) and Cortex-M7 with FPU (AT611) Software Developer Errata Notice, SDEN-1068427 v11.0 (2024-05-28), erratum 440977 (formerly 837070), "Increasing priority using a write to BASEPRI does not take effect immediately": present in r0p1, fixed in r0p2; workaround `CPSID i`, `MSR BASEPRI`, `CPSIE i` (17.1, 17.3).
- [B] Arm, ARM Cortex-M Programming Guide to Memory Barrier Instructions, Application Note 321 (DAI 0321A, 2012-09-17), 3.5: "All use of DMB is redundant due to the inherent ordering of all loads and stores on Cortex-M3 and Cortex-M4" (41.5).
- [B] Arm Cortex-M3 Technical Reference Manual (DDI 0337G), 5.6: a tail-chained ISR "starts execution six cycles after exiting the previous ISR". [C] J. Yiu (Arm), "A Beginner's Guide on Interrupt Latency - and Interrupt Latency of the Arm Cortex-M processors", Arm Community blog (2016-04-01): 12-cycle interrupt latency on Cortex-M3 and M4 with zero-wait-state memory (1.2, 20.4).
- [B] Bosch Sensortec BNO055 driver header (`bno055.h`, as distributed in Microchip ASF): `PAGE_ID` 0x07, `CHIP_ID` 0x00, `TEMP` 0x34, `OPR_MODE` 0x3D, `SYS_TRIGGER` 0x3F, separate page 0 and page 1 register sets, `OPERATION_MODE_CONFIG` 0x00 (12.3).
- [A] zephyrproject-rtos/zephyr `kernel/timeout.c` at a210fcb3cb6e (2026-07-28) and FreeRTOS/FreeRTOS-Kernel `tasks.c` at ce221a8bb468 (2026-08-07), read as text for the relative-timeout rounding of each kernel (Appendix E.2).

Reading context [R]; no rule rests on these:

- Leveson and Turner, Therac-25; Ariane 5 flight 501 inquiry report; Reeves, Mars Pathfinder priority inversion; GAO IMTEC-92-26 (Patriot); Cloudflare leap-second post; JSOF Ripple20; Forescout Amnesia:33; NVD CVE-2021-22156 (BadAlloc); Armis Urgent/11; Zephyr advisories; ATSB AO-2008-070 (Qantas 72); JPL Mars Polar Lander report; Miller and Valasek (Jeep); LimitedResults (nRF52 APPROTECT); Hale, "A lesson in timing attacks".
- SEI CERT C (INT30-C, INT31-C, INT33-C, INT34-C, EXP33-C, EXP36-C, DCL39-C, ERR33-C, MSC06-C, FLP rules); Holzmann, "The Power of 10"; Barr Group Embedded C Coding Standard; Dietz et al., "Understanding integer overflow in C/C++"; Eide and Regehr, "Volatiles are miscompiled"; Regehr, "A guide to undefined behavior"; MISRA C:2012 rules 17.2, 21.3, Dir 4.12 (paywalled, not read).
- avr-libc: `<util/atomic.h>`, `<avr/sleep.h>`; Arduino `millis()`; FreeRTOS Cortex-M interrupt priorities; Rust embedded book (typestate); RP2040 datasheet errata; ST RM0090 (flash latency, USART `CR1`); ATmega32U4 fuses; Linux DMA API HOWTO; littlefs DESIGN.md; ESP-IDF OTA and secure boot v2; ArduPilot failsafes; Marlin thermal protection; Klipper `verify_heater`; GPS week rollover.
- Ganssle: watchdog pages, The Embedded Muse; Samek: PSiCC2, active objects, event-driven material; Barr, "Top 10 Causes of Nasty Firmware Bugs" (embeddedgurus.com, 2010-12) and "Five top causes of nasty embedded software bugs" (*Embedded Systems Design*, April 2010); Koopman, *Better Embedded System Software* and lecture series; Beningo; White, *Making Embedded Systems*; Hubris reference; Saks (volatile columns); Jones (Embedded Gurus); Grenning, *TDD for Embedded C*; Walls; Feabhas blog.
- Elm, "Compiler errors for humans"; Rust RFC 1644 (default and expanded errors); rustc diagnostics guide.
- AUTOSAR OS timing protection (context for the execution-time monitor of 20.4; not read).

## Compiler implementation [R]

Context for the pipeline of section 29; the pipeline is specified there, not here.

- matklad, "Three architectures for a responsive IDE"; rust-analyzer "durable incrementality" and architecture docs; Salsa; rustc-dev-guide (incremental compilation, in detail; profiling); Matsakis, "Incremental compilation" (2015); Zig devlogs 2024-2025, Kristoff, "Zig's new relationship with LLVM"; Lean 4 docs and Lake; Roc compiler README; Buck2 architecture (DICE); Sorbet; Nethercote, perf book and "How to speed up the Rust compiler".
- Lattner et al., "MLIR" (CGO 2021) and MLIR rationale; RFC 1211 and "Introducing MIR"; Zig `Zir.zig`/`Air.zig`; Swift SIL docs and Groff/Lattner LLVM Dev Meeting 2015; Cranelift IR docs; LLVM LangRef; rowan; Lippert, "Red-green trees"; Roslyn overview.
- SPARK/GNATprove user guide; Why3; Frama-C WP manual; Dafny reference and blog (verification caching); Cousot et al., Astree (PLDI 2003); AbsInt aiT and StackAnalyzer; Wilhelm et al., "The worst-case execution-time problem" (TECS 2008); CBMC.
- Pike, "Go at Google: language design in the service of software engineering"; Nim compiler docs (C backend); CMake `UNITY_BUILD`; ccache.

## Control, DSP and LTI [R]

Context for section 34; every certificate there is checked by the engine (36), not taken from a text.

- Franklin, Powell, Workman, *Digital Control of Dynamic Systems*; Astrom and Wittenmark, *Computer-Controlled Systems*; Astrom, Hagander, Sternby, "Zeros of sampled systems" (1984); Oppenheim and Schafer, *Discrete-Time Signal Processing*; Jackson, roundoff noise and limit cycles (1970); Claasen, Mecklenbraeuker, Peek (1973); Ebert, Mazo, Taylor (1969); Rader and Gold (coupled form); Mullis and Roberts (1976); Middleton and Goodwin (delta operator); Lyons, *Understanding DSP*; Thiran (1971).
- Kharitonov (1978); Bartlett, Hollot, Huang, Edge Theorem (1988); Bhattacharyya, Chapellat, Keel, *Robust Control: The Parametric Approach*; Zadeh and Desoer (mapping theorem); Nemirovskii (NP-hardness of interval matrix stability); Boyd, El Ghaoui, Feron, Balakrishnan, *LMIs in System and Control Theory*; de Oliveira, Bernussou, Geromel (parameter-dependent Lyapunov, discrete); Blanchini and Miani, *Set-Theoretic Methods in Control*; Gilbert and Tan (1991); Hu and Lin, *Control Systems with Actuator Saturation*; Astrom and Hagglund (back-calculation anti-windup); Khalil, *Nonlinear Systems*.
- [C] Astrom and Murray, *Feedback Systems*, 2nd ed., ch. 11 (PID control, integrator windup; standard textbook): the `back_calc(kb)` anti-windup of `std.control` (34.5).
- Cervin, Lincoln, Arzen et al., Jitterbug and "How does control timing affect performance?" (IEEE CSM 2003); Feiertag, Richter, Nordlander, Jonsson, "A compositional framework for end-to-end path delay calculation of automotive systems under different path semantics" (2008); MARTE (OMG) `SaStep`, `SaEndToEndFlow`, VSL.
- Moler and Van Loan, "Nineteen dubious ways"; Bartels and Stewart (1972); Laub, numerically reliable control computations; Varga, balanced realizations; Rump, INTLAB `verifyeig`; Feret, "Static analysis of digital filters" (2004); Monniaux (2005); Feron, "From control systems to control software" (IEEE CSM 2010); Roux, Jobredeaux, Feron.
- MATLAB `c2d`, `absorbDelay`, `thiran`, `tf` vs `ss` guidance; python-control; ControlSystems.jl; CMSIS-DSP biquad DF1/DF2T documentation; Simulink Embedded Coder fixed-point guidance; Lustre/SCADE.

## Systems and kernels [R]

Context for sections 21, 37 and 41.

- Hubris reference manual and Biffle's posts; Levy et al., Tock (SOSP 2017) and "Ownership is Theft" (PLOS 2015); Klein et al., seL4 (SOSP 2009) and the proof assumptions; Boos et al., Theseus (OSDI 2020); Rust-for-Linux docs (fallible allocation, pin-init); Duffy, "Safe native code" (Midori); Hallgren et al., House (ICFP 2005); Zephyr kernel objects (static vs dynamic); FreeRTOS static allocation; Burns, Dobbing, Vardanega, Ravenscar guide; SPARK user guide (ownership, `Subprogram_Variant`); RTIC.
- Leung and Whitehead (1982), deadline-monotonic optimality; Audsley, Burns, Richardson, Tindell, Wellings (1993); Joseph and Pandya (1986); Baker, SRP (1991).
- Self-suspending tasks: Chen, Nelissen, Huang et al., "Many suspensions, many problems: a review of self-suspending tasks in real-time systems" (Real-Time Systems 55, 2019; [C] openaccess.city.ac.uk/id/eprint/26150), and the errata series on jitter-based suspension analysis. Response times in v0 and v0.5 use only the suspension-oblivious bound, whose soundness does not depend on these papers; a jitter-based suspension analysis is a v1 item admitted only after its soundness is checked against them (decision [33.60](../../05_build_policy_and_semantics/s33_decision_index.md)).
