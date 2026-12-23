R10201 syntax_unexpected
a second `?` in one type position: one `?` may start a type and one may follow each prefix constructor (`[]?T`, `&?T`), so `??T` and `[]??T` are refused (3. Syntax, grammar section 5, and CST check 12); not waivable
fix: write one `?`
