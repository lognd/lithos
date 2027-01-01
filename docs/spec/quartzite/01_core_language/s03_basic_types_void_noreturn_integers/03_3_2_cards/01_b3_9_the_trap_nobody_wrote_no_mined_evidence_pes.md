# 3.2 Cards (continued)

Status: current

**B3.9 -- the trap nobody wrote.** *(no mined evidence; motivated by [I-7] and B8.1.)*

C:
```c
uint8_t retries; retries += 1;               // wraps at 256; no line says so
```
Quartzite, naive: `var retries: u8 = 0; retries += 1;` -- `Q27202 decision_compound_assign_mode_missing: retries += 1: retries has no store mode and policy.int.compound_assign is unset; declare it sat or wrapping, or write +|= / +%= (stage 2)`.

Quartzite, correct:
```quartzite
var retries: u8 sat = 0;                     // or: retries +|= 1;
retries += 1;
```
C, correct: `if (retries < UINT8_MAX) retries++;`

Why: a std `.trap` default would compile a program with a panic site that no line of it contained, and `release` builds would then refuse what `debug` builds accept. Overflow behaviour is a decision with three answers and no superset; the binding or the operator now states it, one word, and a project that wants trapping writes `int.compound_assign: trap` once, counted.

---

