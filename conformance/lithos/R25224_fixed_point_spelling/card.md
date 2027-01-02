R25224 fixed_point_spelling
an old fixed-point spelling (`sq<m, n>`, `uq<m, n>`, an unlabeled `fixed<iW, n>`); the message says what each reading is and asks which is meant; not waivable
fix: name the stored integer and the fraction, `fixed<i15, frac: 12>`

Refuse: `sq<3, 12>` at 1:9. It prints `fixed<i15, frac: 12>` (as it stood here) and `fixed<i16, frac: 12>` (a TI Q3.12 has 16 bits). No edit is offered.
Accept: `fixed<i15, frac: 12>`. A `sq`/`uq` with three arguments (a range) is not refused here.
