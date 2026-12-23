R10201 syntax_unexpected
a token left after valid type arguments (`a<b>c`, `f(a<b, c>d)`) or after an operand with no operator (`a b`) (3. Syntax, X3 and CST check 12); nothing is dropped; not waivable
fix: write the operator or delete the token
