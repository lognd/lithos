# 12.6 Cards (continued)

Status: current

**B12.12 -- the oversampler and the poll the compiler chose.** *(no mined evidence; mechanism card.)*

C: `ADC1->CFGR2 |= ADC_CFGR2_ROVSE;   // hardware oversampling, OVSS shift 4 truncates; the software mean it replaced rounded`

Quartzite, naive: `let batt = board.adc1.ch(4).sense(.., oversample: 16)` on a part with a hardware oversampler -- `Q27207 decision_oversample_path_missing: batt: oversample 16 can lower to the hardware oversampler or mean(16), which round differently; write via: .hw or via: .mean (stage 2)`; `imu.gyro.read() within 5ms` on a part with an `int` pin and a status bit -- `Q27208 decision_sensor_ready_path_missing: imu.gyro: ready can be the int pin or a STATUS poll; write ready: .pin or .poll(every: d)`.

Quartzite, correct:
```quartzite
let batt = board.adc1.ch(4).sense(from: board.batt_chain, oversample: 16, via: .hw);   // ref, rails and noise come from the chain (12.1)
let imu = board.i2c1.part(bno055, at: 0x28, mode: .imu, ready: .pin);
```
C, correct: the same choices, made in the init code and invisible at the read.

Why: two lowerings that differ in rounding or in latency and current are two programs; the profile says which exist, the program says which it wants, one word each.

**B12.13 -- the margin std picked.** *(no mined evidence; mechanism card.)*

C: `#define ALIAS_MARGIN_DB 40   // from an app note; nobody remembers why 40`

Quartzite, naive: `let mic = board.adc1.ch(2).sense(.., bandwidth: 4kHz);` under `..std.policy` -- `Q07215 decision_adc_alias_margin_missing: alias margin of mic unspecified and policy.adc.alias_margin is unset; write alias_margin: 40dB (stage 0)`.

Quartzite, correct:
```quartzite
let mic = board.adc1.ch(2).sense(ref: board.vrefint, rails: 3, bandwidth: 4kHz, alias_margin: 60dB);   // other arguments not shown; no sense_chain on this board; with one, the attenuation comes from the chain's bw and m is still written (12.2)
```
C, correct: the constant, with its reason in a comment.

Why: a threshold has no superset, so a std number is an opinion the program never gave (rule 17). std carries no `adc.alias_margin`, `rot3.err_bound`, `anytime.diverges_after`, `input.level_retries` and `input.remask_bus_retries`; each is written at its site or once in the program's `policy` (`Q07215 decision_adc_alias_margin_missing`, `Q27203 decision_rot3_err_bound_missing`, `Q27205 decision_anytime_diverges_after_missing`, `Q37212 decision_level_retries_missing`, `Q37213 decision_remask_bus_retries_missing`).

---

