R25414 operand_outside_domain
`<op>` over `<expr>` whose worst-case interval `<lo>..=<hi>` leaves the domain of `<op>` (a divisor containing zero, a negative `sqrt` or `log` operand)
fix: narrow the operand or write the guard `given <expr> > 0`
