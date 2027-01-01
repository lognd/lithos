# 2.5 Cards

Status: current

**B2.1 -- the literal that is an integer.** ArduPilot/ardupilot@355d8465 (2026-04-10), MarlinFirmware/Marlin@1a397825, simplefoc/Arduino-FOC@36e3da80.

C:
```c
float jerk_time = powf(x, 1/3);          // 1/3 == 0, powf returns 1.0f
#define Z_STEPS (200*8/3)                // 533, not 533.33
```
Quartzite, naive:
```quartzite
let jerk_time = pow(x, 1/3);
const z_steps: u16 = 200*8/3;
```
Error: in a const-evaluable subexpression `/` is exact rational division (section 3), so `1/3` is one third; passing it to the `f32` parameter is a store that is not exact, `Q25008 literal_inexact_float_store: 1/3 is not exact in f32; write (1/3).to(f32, .round)` (2.3). `const z_steps: u16 = 200*8/3` is `Q25103 const_not_integer: const 1600/3 is not an integer; write .to(u16, .round)` (stage 2, const eval).

Quartzite, correct:
```quartzite
let jerk_time = pow(x, (1/3).to(f32, .round));
const z_steps = (200*8/3).to(fixed<u32, frac: 8>, .round);
```
C, correct:
```c
float jerk_time = powf(x, 1.0f/3.0f);
#define Z_STEPS (200.0*8/3)
```
Why: the C fix is a suffix the reader must remember on every literal in every constant expression, and it regresses on the next refactor (Arduino-FOC@36e3da80 reintroduced it while *removing* double constants). A Quartzite constant expression has no type until it is stored, so it cannot truncate on its own; the store names the destination and the rounding. One word longer than C at the `pow` (the rounding into `f32` is written at the store, as every other loss is), and it cannot regress.

**B2.2 -- `1M` is a millihenry.** *(incident evidence: SPICE's documented scale-factor rules, Appendix C; no mined commit.)*

C / SPICE:
```spice
L1 1 2 1M        ; one millihenry; the author meant one megahenry? no: the author meant 1 MHz on the next line
R1 2 0 1MEG      ; the only way to say mega
```
Quartzite, naive: `let f = 1M;` -- `R10103 unit_bare_si_prefix: bare prefix 'M'; write 1MHz or 1e6`. `let l = 1mH; let r = 1MOhm;` -- both legal, case-sensitive, different dimensions.

Quartzite, correct: `let l = 1mH;` and, where two confusable voltages meet, `R10105 literal_prefix_case_confusable: 1mV and 1MV differ only in prefix case; write 1e-3V or 1e6V`.

C, correct: SPICE added `MEG`; Pint and Frink are case-sensitive and renamed `min`/`in`/`h` to avoid clashes (Appendix C).

Why: a case-insensitive unit grammar is the one documented disaster in the survey (SPICE `M` vs `MEG`, `1F` as a femtofarad); case-sensitive plus "no bare prefix" removes the class, and the confusable-pair check covers the one hole (`f32` storage) that dimension and interval checks do not.

**B2.3 -- the struct literal in the condition.** *(language evidence: Rust `NO_STRUCT_LITERAL`, Go spec "composite literal must appear within parentheses"; no mined commit.)*

Rust:
```rust
if cfg == Ctrl { mode: Pwm, en: true } { .. }   // parse error: struct literal not allowed here
```
Quartzite: `if cfg == Ctrl(mode: .pwm, en: true) { .. }` -- constructors are calls; `{` after a non-keyword is always a parse error with the fix named.

Why: Rust and Go each carry a special-case rule and a special-case error for this; a language with named arguments does not need struct literals at all, so the ambiguity has no spelling.

**B2.4 -- `a & b == c`.** *(language evidence: Swift SE-0077 "precedence between + and & is not defined"; Rust clippy `precedence`; universal C trap since `==` binds tighter than `&`.)*

C:
```c
if (flags & MASK == MASK) ...     // parsed as flags & (MASK == MASK), i.e. flags & 1
```
Quartzite, naive: `if flags & mask == mask { }` -- `R10205 precedence_undefined_between_groups: bitwise '&' and relational '==' have no defined precedence; parenthesize`.

Quartzite, correct: `if (flags & mask) == mask { }`, or `if mask in flags { }` on a `flags` type.

C, correct: `if ((flags & MASK) == MASK)`; most style guides mandate the parentheses because the compiler will not.

Why: the fix is the parentheses the author should have written; the only change is that omitting them is refused instead of silently reading as the wrong thing. Swift is the shipped precedent.

**B2.5 -- `||` where `|` was meant.** zephyr@9493af937 (2025-06-04: logical OR in the stm32u5 USB clock-disable-in-sleep mask), betaflight@4c9c8106 (2025-05-20: logical OR in register value definitions), linux@4d2b036994 (2026-04-09: `&&` for `&` applied every errata patch whenever any one was detected), PX4@868a8841 [title] (the reverse slip) *(verified)*. Class N15; 60 subject matches in the embedded mirrors.

C:
```c
mask = RCC_AHB2SMENR_OTGSMEN || RCC_AHB2SMENR_USBPHYSMEN;   // 1, not the two bits
if (detected && ERRATA_X) apply_x();                        // any nonzero 'detected' applies X
```
Quartzite, naive: `let mask: Smenr = .otg or .usbphy;` -- `Q25207 logic_op_non_bool: 'or' takes bool; found flags Smenr (stage 2)`. `if detected and .errata_x { }` -- `Q25207 logic_op_non_bool: 'and' takes bool; found flags Errata`.

Quartzite, correct: `let mask: Smenr = .otg | .usbphy;` / `if .errata_x in detected { apply_x(); }`

C, correct: `mask = A | B;` / `if (detected & ERRATA_X)`.

Why: the C operators differ by one character and both type on integers. The word operators take only `bool` and the symbol operators never do, so each slip is a type error at the site. 3.1 implies this (`bool` is not an integer); grammar rule 10 states it so the message can name it.

**B2.6 -- the gain that was never 0.1.** *(no mined evidence; search keywords: 0.1f, float literal, not exactly representable, rounding of constant.)*

C:
```c
const float kp = 0.1f;                       // 0.100000001490116; the controller is tuned for 0.1
```
Quartzite, naive: `const kp: f32 = 0.1;` -- `Q25008 literal_inexact_float_store: 0.1 is not exact in f32 (nearest 0.100000001490116); write 0.1.to(f32, .round) (stage 2)`.

Quartzite, correct:
```quartzite
const kp: f32 = 0.1.to(f32, .round);         // the loss is on the line that loses
```
C, correct: `const float kp = 0.1f;` with a comment, or a value chosen to be exact (`0.125f`).

Why: the stored value differs from the written one, and rule 1 puts every loss at the point of loss; a literal that rounded silently would be the one place the compiler rounded on its own. Exact literals (`0.5`, `0.25`, `20degC` into a `degC<f32>`) stay silent, so the cost lands only where a value really changes.
