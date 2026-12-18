# Q26504 `aw_gain_out_of_range`

Status: stub

Decision N14-L600 (ruling R4), lithos 4.12. The `back_calc` anti-windup gain `kb`, with sample period `ts`, must satisfy `0 < kb*ts <= 1` as an exact rational. Refused: `kb*ts` = 2; `kb*ts` = 1 + 1/1000; `kb*ts` = 0; `kb = 0Hz`; a negative `kb`. Accepted: `kb*ts` = 1; `kb*ts` = 1/40000. Primary span: the `kb` value.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the 4.12 checks writes the refuse/accept pair. Nothing was run.

A5 narrowing tie vectors (4.12 step 7, `st.i = round_even(st.i + di)`, one narrowing; they belong to the lowering test, listed here so the pair is not lost):

| i | e | ki*ts | result |
|---|---|---|---|
| 1 | 25 | as the 4.12 example | 2 |
| -1 | 25 | same | 0 |
| 2 | 25 | same | 4 |
| 0 | 25 | same | 2 |
| 1 | -25 | same | 0 |
| 1 | 5 | 1/10 | 2 |
