# 41Q73AQ -- G.1b `regen` retime after N14-M214: decision row and out-of-scope edits
Status: current

Ticket ~41Q73AQ, the follow-up to N14-M214 (open_items_design audit, section 3). Edited on the
branch: quartzite app G.1b (`regen` writes carry `within 10us orelse fault(.brake_link)`; the
run line and `progress` comments give the derivation). This file holds the decision row and
the out-of-scope old/new edits.

## Numbers checked

| Claim (audit section 3, N14-M214) | Check | Result |
|---|---|---|
| `31.2 V + 10 A x 130.1 us / 376 uF = 34.66 V` | 1301 uC / 376 uF = 3.460 V | holds |
| headroom to 35 V ends at 142.9 us | (35 - 31.2) V x 376 uF / 10 A = 142.88 us | holds |
| frame 3.2 us at 10 MHz | 32 bits / 10 MHz; `f_sck_max: 10MHz` is galena 6.11 `bus_link` | holds (the 32-bit length is not stated anywhere in the spec: unverified) |
| MCU divider 170 MHz / 32 | 5.3125 MHz, 32 bits = 6.02 us | holds; the audit's "toward 133 us" is wrong: 122.9 + 6.0 = 128.9 us |
| the frame "adds to the 122.9 us sum, which then passes 125 us" | 12.7's latency is period + deadline + commit wait + chain + age. The write is one `fpga_link` transaction inside the `regen` release (17.2a: `T!E`, `within d`, cost in the RTA row), so it ends before `regen`'s response, which `D = 20 us` bounds. The deadline term already covers the frame | rejected: the sum stays 122.9 us and `within 125us` holds |

Conditions: `regen` still meets `D = 20 us` with the frame as suspension `S_i <= 6.1 us` (G.1b states no RTA row values; with G.1's 0.5-scaled values, `C` about 4.6 us with cover, tick 1.24 us, `B` 0.25 us, `S` 6.1 us, R is about 12 us). Only if galena's commit wait were counted from the frame's start, or the transaction lowering (0.2) posted the write after the release ends, would the frame add a term; then the 130 us figure applies (128.9 us worst case, inside the 142.9 us headroom).

## Decision row (DECISIONS.md, after N14-Q163)

```text
| <a id="n14-q164"></a>N14-Q164 | The `esc_f` H14 bound stays `within 125us` (amends N14-M214's cost clause): a `regmap` write over a 12.3 driver is a `waits` transaction inside the writing release, so it ends within that release's response and 12.7's deadline term covers it; G.1b's `regen` writes `brake_duty` `within 10us orelse fault(.brake_link)` and the frame (3.2 us at 10 MHz, at most 6.1 us at the MCU divider) is a suspension in its RTA row. If the 0.2 lowering posts writes past the release end, the bound becomes `within 130us` (128.9 us worst case, headroom 142.9 us). | the audit added the frame on top of the deadline that already bounds it; keeping 125 us leaves cuprite 7.19 and galena 6.11 unchanged | [quartzite G.1b](quartzite/08_appendices/app_g_worked_examples.md), [quartzite 12.7](quartzite/02_numerics_and_measurement/s12_sensors_and_measurement/07_12_7_board_rows_quartzite_proves.md) |
```

## Out-of-scope old/new

- DECISIONS.md N14-M214, rationale cell, old: `the `esc_f` clamp bound moves from 125 us to about 130 us` new: `the `esc_f` clamp bound stays 125 us (N14-Q164)`. Its decision cell `G.1b and the `esc_f` H14 bound are retimed for the frame` new: `G.1b's `regen` is retimed for the frame (N14-Q164)`.
- No cuprite 7.19 or galena 6.11 edit is needed (the bound is unchanged).
