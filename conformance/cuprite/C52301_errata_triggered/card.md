Status: current

Rule: Facet rule (7.3, `errata`): a board fact that meets an erratum trigger for any `silicon_rev` in the case set is refused; fixture `fx_mcu_err` erratum `fx_e1` (revision `a`) triggers on `pa0 as adc1.in1`.

Refused, `C52301 errata_triggered`: `net n: analog { u2.pa0 as adc1.in1, s.o }` (src/board.cup); `unused { u2.pa1 }: nc;` (src/board.cup)

Fix: `net n: analog { u2.pa1 as adc1.in2, s.o }` (src/board.cup); `unused { u2.pa0 }: nc;` (src/board.cup)
